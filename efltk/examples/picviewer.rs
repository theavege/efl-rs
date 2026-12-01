//! A small image viewer built only with efltk widgets and the `Component` trait.
//!
//! Browse directories in the left pane and select an image to view it.
//! Previous/Next navigate images in the current directory; the toolbar also
//! provides fit and zoom controls.
//!
//! ```sh
//! cargo run -p efltk --example picviewer
//! ```

#![forbid(unsafe_code)]

use efltk::prelude::*;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

struct BrowserEntry {
    label: String,
    path: PathBuf,
    is_directory: bool,
}

#[derive(Default)]
struct ViewerState {
    directory: PathBuf,
    entries: Vec<BrowserEntry>,
    images: Vec<PathBuf>,
    current_image: Option<usize>,
    zoom: f64,
    status: String,
}

enum ViewerEvent {
    OpenDirectory(PathBuf),
    GoParent,
    StartupError(String),
    SelectEntry(i32),
    Previous,
    Next,
    ZoomOut,
    Fit,
    ZoomIn,
}

struct PicViewer {
    files: efltk::List,
    photo: std::cell::RefCell<Option<efltk::Photocam>>,
    status: efltk::Label,
    rendered_entries: std::cell::RefCell<Vec<String>>,
    loaded_image: std::cell::RefCell<Option<PathBuf>>,
    displayed_zoom: std::cell::Cell<Option<f64>>,
}

impl Component for PicViewer {
    type Event = ViewerEvent;
    type State = ViewerState;

    fn new(parent: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let root = efltk::Box::new(parent)
            .with_padding(8)
            .with_weight(true, true);

        let toolbar = efltk::Box::new(&root).with_horizontal(true);
        efltk::Button::new(&toolbar).with_text("Up").with_callback({
            let sender = sender.clone();
            move |_| send(&sender, ViewerEvent::GoParent)
        });
        efltk::Button::new(&toolbar)
            .with_text("Previous")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, ViewerEvent::Previous)
            });
        efltk::Button::new(&toolbar)
            .with_text("Next")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, ViewerEvent::Next)
            });
        efltk::Button::new(&toolbar).with_text("-").with_callback({
            let sender = sender.clone();
            move |_| send(&sender, ViewerEvent::ZoomOut)
        });
        efltk::Button::new(&toolbar)
            .with_text("Fit")
            .with_callback({
                let sender = sender.clone();
                move |_| send(&sender, ViewerEvent::Fit)
            });
        efltk::Button::new(&toolbar).with_text("+").with_callback({
            let sender = sender.clone();
            move |_| send(&sender, ViewerEvent::ZoomIn)
        });

        let content = efltk::Box::new(&root)
            .with_horizontal(true)
            .with_weight(true, true);
        let files = efltk::List::new(&content)
            .with_min_size(220, 360)
            .with_weight(false, true)
            .with_callback({
                let sender = sender.clone();
                move |list| send(&sender, ViewerEvent::SelectEntry(list.value()))
            });
        let photo = efltk::Photocam::new(&content).with_weight(true, true);
        let status = efltk::Label::new(&root).with_weight(true, false);

        let viewer = Self {
            files,
            photo: std::cell::RefCell::new(Some(photo)),
            status,
            rendered_entries: std::cell::RefCell::new(Vec::new()),
            loaded_image: std::cell::RefCell::new(None),
            displayed_zoom: std::cell::Cell::new(None),
        };

        match std::env::current_dir() {
            Ok(directory) => send(&sender, ViewerEvent::OpenDirectory(directory)),
            Err(error) => send(
                &sender,
                ViewerEvent::StartupError(format!("Cannot determine current directory: {error}")),
            ),
        }

        viewer
    }

    fn handle(event: Self::Event, state: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match event {
            ViewerEvent::OpenDirectory(directory) => {
                open_directory(state, directory);
            }
            ViewerEvent::GoParent => {
                if let Some(parent) = state.directory.parent().map(Path::to_path_buf) {
                    open_directory(state, parent);
                }
            }
            ViewerEvent::StartupError(message) => state.status = message,
            ViewerEvent::SelectEntry(index) => {
                if let Ok(index) = usize::try_from(index)
                    && let Some((path, is_directory)) = state
                        .entries
                        .get(index)
                        .map(|entry| (entry.path.clone(), entry.is_directory))
                {
                    if is_directory {
                        open_directory(state, path);
                    } else {
                        open_image(state, path);
                    }
                }
            }
            ViewerEvent::Previous => navigate(state, -1),
            ViewerEvent::Next => navigate(state, 1),
            ViewerEvent::ZoomOut => change_zoom(state, 1.0 / 1.25),
            ViewerEvent::Fit => set_zoom(state, 0.0),
            ViewerEvent::ZoomIn => change_zoom(state, 1.25),
        }
        true
    }

    fn update(&self, state: &Self::State) {
        let labels = state
            .entries
            .iter()
            .map(|entry| entry.label.clone())
            .collect::<Vec<_>>();
        if self.rendered_entries.borrow().as_slice() != labels.as_slice() {
            self.files.clear();
            for label in &labels {
                self.files.add(label);
            }
            *self.rendered_entries.borrow_mut() = labels;
        }

        let mut status = state.status.clone();
        let mut image_changed = false;
        if let Some(path) = state
            .current_image
            .and_then(|index| state.images.get(index))
        {
            let path = path.clone();
            if self.loaded_image.borrow().as_ref() != Some(&path) {
                let filename = path.to_string_lossy();
                let loaded = self
                    .photo
                    .borrow()
                    .as_ref()
                    .is_some_and(|photo| photo.set_file(&filename));
                if loaded {
                    *self.loaded_image.borrow_mut() = Some(path.clone());
                    image_changed = true;
                } else {
                    status = format!("Cannot load image: {}", path.display());
                }
            }
        }

        if image_changed || self.displayed_zoom.get() != Some(state.zoom) {
            let mut photo = self.photo.borrow_mut();
            if let Some(widget) = photo.take() {
                *photo = Some(widget.with_zoom(state.zoom));
                self.displayed_zoom.set(Some(state.zoom));
            }
        }

        self.status.set_text(&status);
    }
}

impl PicViewer {
    fn start() -> EflResult<()> {
        <Self as Component>::run("Picviewer", 760, 500)
    }
}

fn send(sender: &Sender<ViewerEvent>, event: ViewerEvent) {
    sender.send(event).expect("viewer component is mounted");
}

fn open_directory(state: &mut ViewerState, directory: PathBuf) {
    match read_directory(&directory) {
        Ok(entries) => {
            state.images = entries
                .iter()
                .filter(|entry| !entry.is_directory)
                .map(|entry| entry.path.clone())
                .collect();
            state.entries = entries;
            state.directory = directory.clone();
            state.current_image = None;
            state.status = format!("{} - select an image", directory.display());
        }
        Err(error) => {
            state.status = format!("Cannot read {}: {error}", directory.display());
        }
    }
}

fn open_image(state: &mut ViewerState, path: PathBuf) {
    state.current_image = state.images.iter().position(|image| image == &path);
    state.status = format!("{}  |  {}", path.display(), zoom_label(state.zoom));
}

fn navigate(state: &mut ViewerState, direction: isize) {
    if state.images.is_empty() {
        return;
    }
    let index = match state.current_image {
        Some(index) => {
            (index as isize + direction).clamp(0, state.images.len() as isize - 1) as usize
        }
        None if direction < 0 => state.images.len() - 1,
        None => 0,
    };
    if let Some(path) = state.images.get(index).cloned() {
        open_image(state, path);
    }
}

fn set_zoom(state: &mut ViewerState, zoom: f64) {
    state.zoom = zoom;
    state.status = match state
        .current_image
        .and_then(|index| state.images.get(index))
    {
        Some(path) => format!("{}  |  {}", path.display(), zoom_label(zoom)),
        None => format!("{}  |  {}", state.directory.display(), zoom_label(zoom)),
    };
}

fn change_zoom(state: &mut ViewerState, factor: f64) {
    let zoom = if state.zoom == 0.0 {
        if factor > 1.0 { 1.25 } else { 0.8 }
    } else {
        (state.zoom * factor).clamp(0.1, 8.0)
    };
    set_zoom(state, zoom);
}

fn read_directory(directory: &Path) -> io::Result<Vec<BrowserEntry>> {
    let mut directories = Vec::new();
    let mut images = Vec::new();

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
        let name = item.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            directories.push(BrowserEntry {
                label: format!("[{name}]"),
                path,
                is_directory: true,
            });
        } else if file_type.is_file() && is_image(&path) {
            images.push(BrowserEntry {
                label: name,
                path,
                is_directory: false,
            });
        }
    }

    directories.sort_by_key(|entry| entry.label.to_lowercase());
    images.sort_by_key(|entry| entry.label.to_lowercase());
    directories.extend(images);
    Ok(directories)
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "avif" | "bmp" | "gif" | "jpeg" | "jpg" | "png" | "svg" | "tif" | "tiff" | "webp"
            )
        })
}

fn zoom_label(zoom: f64) -> String {
    if zoom == 0.0 {
        "Fit".to_string()
    } else {
        format!("{:.0}%", zoom * 100.0)
    }
}

fn main() -> EflResult<()> {
    PicViewer::start()
}
