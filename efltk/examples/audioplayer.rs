//! A small audio player built with efltk widgets and the `Component` trait.
//!
//! Browse audio files, build a playlist, and control playback.
//!
//! ```sh
//! cargo run -p efltk --example audioplayer
//! ```

#![forbid(unsafe_code)]

use efltk::prelude::*;
use std::{
    cell::{Cell, RefCell},
    fs, io,
    path::{Path, PathBuf},
};

struct BrowserEntry {
    label: String,
    path: PathBuf,
    is_directory: bool,
}

#[derive(Default)]
struct PlayerState {
    directory: PathBuf,
    entries: Vec<BrowserEntry>,
    playlist: Vec<PathBuf>,
    selected_entry: Option<usize>,
    selected_track: Option<usize>,
    current_track: Option<usize>,
    playing: bool,
    status: String,
    transport: Transport,
    transport_revision: u64,
}

#[derive(Clone, Copy, Default)]
enum Transport {
    Play,
    Pause,
    #[default]
    Stop,
}

enum PlayerEvent {
    OpenDirectory(PathBuf),
    OpenSelectedDirectory,
    GoParent,
    SelectEntry(i32),
    AddSelected,
    AddAll,
    SelectTrack(i32),
    RemoveTrack,
    ClearPlaylist,
    PlayPause,
    Stop,
    Previous,
    Next,
    PlaybackFailed(PathBuf),
    StartupError(String),
}

struct AudioPlayer {
    browser: efltk::List,
    playlist: efltk::List,
    play_button: efltk::Button,
    status: efltk::Label,
    video: RefCell<Option<efltk::Video>>,
    sender: Sender<PlayerEvent>,
    rendered_entries: RefCell<Vec<String>>,
    rendered_playlist: RefCell<Vec<String>>,
    loaded_track: RefCell<Option<PathBuf>>,
    transport_revision: Cell<u64>,
}

impl Component for AudioPlayer {
    type Event = PlayerEvent;
    type State = PlayerState;

    fn new(parent: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let root = efltk::Box::new(parent)
            .with_padding(8)
            .with_weight(true, true);

        let browser_toolbar = efltk::Box::new(&root).with_horizontal(true);
        efltk::Button::new(&browser_toolbar)
            .with_text("Up")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::GoParent)
            });
        efltk::Button::new(&browser_toolbar)
            .with_text("Open Folder")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::OpenSelectedDirectory)
            });
        efltk::Button::new(&browser_toolbar)
            .with_text("Add")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::AddSelected)
            });
        efltk::Button::new(&browser_toolbar)
            .with_text("Add All")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::AddAll)
            });

        let columns = efltk::Box::new(&root)
            .with_horizontal(true)
            .with_weight(true, true);

        let browser_column = efltk::Box::new(&columns).with_weight(true, true);
        efltk::Label::new(&browser_column).with_text("Music folder");
        let browser = efltk::List::new(&browser_column)
            .with_weight(true, true)
            .with_callback({
                let sender = sender.clone();
                move |list| send(&sender, PlayerEvent::SelectEntry(list.value()))
            });

        let playlist_column = efltk::Box::new(&columns).with_weight(true, true);
        efltk::Label::new(&playlist_column).with_text("Playlist");
        let playlist = efltk::List::new(&playlist_column)
            .with_weight(true, true)
            .with_callback({
                let sender = sender.clone();
                move |list| send(&sender, PlayerEvent::SelectTrack(list.value()))
            });

        let controls = efltk::Box::new(&root).with_horizontal(true);
        efltk::Button::new(&controls)
            .with_text("Previous")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::Previous)
            });
        let play_button = efltk::Button::new(&controls)
            .with_text("Play")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::PlayPause)
            });
        efltk::Button::new(&controls)
            .with_text("Stop")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::Stop)
            });
        efltk::Button::new(&controls)
            .with_text("Next")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::Next)
            });
        efltk::Button::new(&controls)
            .with_text("Remove")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::RemoveTrack)
            });
        efltk::Button::new(&controls)
            .with_text("Clear Playlist")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, PlayerEvent::ClearPlaylist)
            });

        let status = efltk::Label::new(&root).with_weight(true, false);
        let video = efltk::Video::new(&root)
            .with_size(1, 1)
            .with_weight(false, false);

        let player = Self {
            browser,
            playlist,
            play_button,
            status,
            video: RefCell::new(Some(video)),
            sender: sender.clone(),
            rendered_entries: RefCell::new(Vec::new()),
            rendered_playlist: RefCell::new(Vec::new()),
            loaded_track: RefCell::new(None),
            transport_revision: Cell::new(0),
        };

        match start_directory() {
            Ok(directory) => send(&sender, PlayerEvent::OpenDirectory(directory)),
            Err(error) => send(
                &sender,
                PlayerEvent::StartupError(format!("Cannot find a music folder: {error}")),
            ),
        }

        player
    }

    fn handle(event: Self::Event, state: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match event {
            PlayerEvent::OpenDirectory(directory) => open_directory(state, directory),
            PlayerEvent::OpenSelectedDirectory => {
                if let Some(entry) = state
                    .selected_entry
                    .and_then(|index| state.entries.get(index))
                {
                    if entry.is_directory {
                        open_directory(state, entry.path.clone());
                    } else {
                        state.status = "Select a folder to open.".to_string();
                    }
                } else {
                    state.status = "Select a folder to open.".to_string();
                }
            }
            PlayerEvent::GoParent => {
                if let Some(parent) = state.directory.parent().map(Path::to_path_buf) {
                    open_directory(state, parent);
                }
            }
            PlayerEvent::SelectEntry(index) => {
                state.selected_entry = usize::try_from(index)
                    .ok()
                    .filter(|index| *index < state.entries.len());
            }
            PlayerEvent::AddSelected => {
                if let Some(entry) = state
                    .selected_entry
                    .and_then(|index| state.entries.get(index))
                {
                    if entry.is_directory {
                        state.status = "Open a folder or select an audio file.".to_string();
                    } else {
                        state.playlist.push(entry.path.clone());
                        state.status = format!("Added {}", entry.label);
                    }
                } else {
                    state.status = "Select an audio file to add.".to_string();
                }
            }
            PlayerEvent::AddAll => {
                let tracks = state
                    .entries
                    .iter()
                    .filter(|entry| !entry.is_directory)
                    .map(|entry| entry.path.clone())
                    .collect::<Vec<_>>();
                if tracks.is_empty() {
                    state.status = "No audio files in this folder.".to_string();
                } else {
                    let count = tracks.len();
                    state.playlist.extend(tracks);
                    state.status = format!("Added {count} tracks.");
                }
            }
            PlayerEvent::SelectTrack(index) => {
                if let Ok(index) = usize::try_from(index)
                    && index < state.playlist.len()
                {
                    state.selected_track = Some(index);
                    play_track(state, index);
                }
            }
            PlayerEvent::RemoveTrack => remove_selected_track(state),
            PlayerEvent::ClearPlaylist => {
                state.playlist.clear();
                state.selected_track = None;
                state.current_track = None;
                state.playing = false;
                set_transport(state, Transport::Stop);
                state.status = "Playlist cleared.".to_string();
            }
            PlayerEvent::PlayPause => {
                if state.playing {
                    state.playing = false;
                    set_transport(state, Transport::Pause);
                    state.status = "Paused.".to_string();
                } else if let Some(index) = state
                    .current_track
                    .or(state.selected_track)
                    .or_else(|| (!state.playlist.is_empty()).then_some(0))
                {
                    play_track(state, index);
                } else {
                    state.status = "Add a track to the playlist first.".to_string();
                }
            }
            PlayerEvent::Stop => {
                state.playing = false;
                set_transport(state, Transport::Stop);
                state.status = "Stopped.".to_string();
            }
            PlayerEvent::Previous => {
                if let Some(index) = state.current_track {
                    play_track(state, index.saturating_sub(1));
                } else if !state.playlist.is_empty() {
                    play_track(state, state.playlist.len() - 1);
                }
            }
            PlayerEvent::Next => {
                if let Some(index) = state.current_track {
                    play_track(
                        state,
                        (index + 1).min(state.playlist.len().saturating_sub(1)),
                    );
                } else if !state.playlist.is_empty() {
                    play_track(state, 0);
                }
            }
            PlayerEvent::PlaybackFailed(path) => {
                state.playing = false;
                set_transport(state, Transport::Stop);
                state.status = format!("Cannot play {}.", path.display());
            }
            PlayerEvent::StartupError(message) => state.status = message,
        }
        true
    }

    fn update(&self, state: &Self::State) {
        let entry_labels = state
            .entries
            .iter()
            .map(|entry| entry.label.clone())
            .collect::<Vec<_>>();
        if self.rendered_entries.borrow().as_slice() != entry_labels.as_slice() {
            self.browser.clear();
            for label in &entry_labels {
                self.browser.add(label);
            }
            *self.rendered_entries.borrow_mut() = entry_labels;
        }
        if let Some(index) = state.selected_entry {
            self.browser.set_value(index as i32);
        }

        let track_labels = state
            .playlist
            .iter()
            .map(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string())
            })
            .collect::<Vec<_>>();
        if self.rendered_playlist.borrow().as_slice() != track_labels.as_slice() {
            self.playlist.clear();
            for label in &track_labels {
                self.playlist.add(label);
            }
            *self.rendered_playlist.borrow_mut() = track_labels;
        }
        if let Some(index) = state.selected_track {
            self.playlist.set_value(index as i32);
        }

        self.play_button
            .set_text(if state.playing { "Pause" } else { "Play" });
        self.status.set_text(&state.status);

        if self.transport_revision.get() != state.transport_revision {
            self.transport_revision.set(state.transport_revision);
            let mut video = self.video.borrow_mut();
            if let Some(video) = video.as_mut() {
                match state.transport {
                    Transport::Play => {
                        if let Some(path) = state
                            .current_track
                            .and_then(|index| state.playlist.get(index))
                        {
                            let path = path.clone();
                            if self.loaded_track.borrow().as_ref() != Some(&path) {
                                if !video.set_file(&path.to_string_lossy()) {
                                    send(&self.sender, PlayerEvent::PlaybackFailed(path));
                                    return;
                                }
                                *self.loaded_track.borrow_mut() = Some(path);
                            }
                            video.play();
                        }
                    }
                    Transport::Pause => video.pause(),
                    Transport::Stop => video.stop(),
                }
            }
        }
    }
}

impl AudioPlayer {
    fn start() -> EflResult<()> {
        <Self as Component>::run("Audio Player", 760, 500)
    }
}

fn send(sender: &Sender<PlayerEvent>, event: PlayerEvent) {
    sender
        .send(event)
        .expect("audio player component is mounted");
}

fn set_transport(state: &mut PlayerState, transport: Transport) {
    state.transport = transport;
    state.transport_revision = state.transport_revision.wrapping_add(1);
}

fn play_track(state: &mut PlayerState, index: usize) {
    if let Some(path) = state.playlist.get(index) {
        state.current_track = Some(index);
        state.selected_track = Some(index);
        state.playing = true;
        state.status = format!("Playing {}", path.display());
        set_transport(state, Transport::Play);
    }
}

fn remove_selected_track(state: &mut PlayerState) {
    let Some(index) = state
        .selected_track
        .filter(|index| *index < state.playlist.len())
    else {
        state.status = "Select a playlist track to remove.".to_string();
        return;
    };

    state.playlist.remove(index);
    state.selected_track = None;
    match state.current_track {
        Some(current) if current == index => {
            state.current_track = None;
            state.playing = false;
            set_transport(state, Transport::Stop);
        }
        Some(current) if current > index => state.current_track = Some(current - 1),
        _ => {}
    }
    state.status = "Track removed.".to_string();
}

fn open_directory(state: &mut PlayerState, directory: PathBuf) {
    match read_directory(&directory) {
        Ok(entries) => {
            state.directory = directory.clone();
            state.entries = entries;
            state.selected_entry = None;
            state.status = directory.display().to_string();
        }
        Err(error) => {
            state.status = format!("Cannot read {}: {error}", directory.display());
        }
    }
}

fn read_directory(directory: &Path) -> io::Result<Vec<BrowserEntry>> {
    let mut directories = Vec::new();
    let mut tracks = Vec::new();

    if let Some(parent) = directory.parent().filter(|parent| *parent != directory) {
        directories.push(BrowserEntry {
            label: "..".to_string(),
            path: parent.to_path_buf(),
            is_directory: true,
        });
    }

    for item in fs::read_dir(directory)? {
        let item = item?;
        let path = item.path();
        let file_type = item.file_type()?;
        let label = item.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            directories.push(BrowserEntry {
                label: format!("[{label}]"),
                path,
                is_directory: true,
            });
        } else if file_type.is_file() && is_audio(&path) {
            tracks.push(BrowserEntry {
                label,
                path,
                is_directory: false,
            });
        }
    }

    directories.sort_by_key(|entry| entry.label.to_lowercase());
    tracks.sort_by_key(|entry| entry.label.to_lowercase());
    directories.extend(tracks);
    Ok(directories)
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "aac" | "flac" | "m4a" | "mp3" | "oga" | "ogg" | "opus" | "wav" | "wma"
            )
        })
}

fn start_directory() -> io::Result<PathBuf> {
    if let Some(music) = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Music"))
        && music.is_dir()
    {
        return Ok(music);
    }
    std::env::current_dir()
}

fn main() -> EflResult<()> {
    AudioPlayer::start()
}
