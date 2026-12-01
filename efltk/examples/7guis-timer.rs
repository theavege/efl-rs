use efltk::prelude::*;

pub enum Msg {
    SetDuration(f64),
    Tick,
    Reset,
}

pub struct Model {
    duration: f64,
    elapsed: f64,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            duration: 10.0,
            elapsed: 0.0,
        }
    }
}

pub struct TimerWidget {
    duration: efltk::Slider,
    progress: efltk::ProgressBar,
    readout: efltk::Label,
    _ticker: efltk::Timer,
}

impl Component for TimerWidget {
    type Event = Msg;
    type State = Model;

    fn update(&self, model: &Self::State) {
        self.duration.update(model.duration);
        self.progress.set_value(if model.duration > 0.0 {
            (model.elapsed / model.duration).clamp(0.0, 1.0)
        } else {
            0.0
        });
        self.readout.set_text(&format!(
            "{:.1} s elapsed / {:.1} s",
            model.elapsed, model.duration
        ));
    }

    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::SetDuration(duration) => {
                model.duration = duration.clamp(0.0, 60.0);
                model.elapsed = model.elapsed.min(model.duration);
            }
            Msg::Tick => {
                model.elapsed = (model.elapsed + 0.1).min(model.duration);
            }
            Msg::Reset => model.elapsed = 0.0,
        }
        true
    }

    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let column = efltk::Box::new(prt).with_padding(12);
        efltk::Label::new(&column).with_text("Adjust the timer duration (0-60 seconds):");

        let duration = efltk::Slider::new(&column)
            .with_range(0.0, 60.0)
            .with_step(0.1)
            .with_value(10.0)
            .with_callback({
                let sender = sender.clone();
                move |widget| {
                    sender.send(Msg::SetDuration(widget.value())).unwrap();
                }
            });
        let readout = efltk::Label::new(&column).with_text("");
        let progress = efltk::ProgressBar::new(&column);
        efltk::Button::new(&column)
            .with_text("Reset")
            .with_callback({
                let sender = sender.clone();
                move |_| sender.send(Msg::Reset).unwrap()
            });

        let ticker = efltk::Timer::new(0.1, move || sender.send(Msg::Tick).is_ok());

        Self {
            duration,
            progress,
            readout,
            _ticker: ticker,
        }
    }
}

fn main() -> EflResult<()> {
    TimerWidget::run("Timer", 480, 240)
}
