use efltk::prelude::*;

pub struct Ranger(efltk::ProgressBar, efltk::Slider, efltk::Spinner);

impl Component for Ranger {
    type Event = f64;
    type State = f64;
    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        *model = msg;
        true
    }
    fn update(&self, model: &Self::State) {
        self.0.set_value(*model);
        self.1.update(*model);
        self.2.update(*model);
    }
    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let row = efltk::Box::new(prt)
            .with_homogeneous(true)
            .with_horizontal(true);
        Self(
            efltk::ProgressBar::new(&efltk::Frame::new(&row).with_text("ProgressBar"))
                .with_icon("home"),
            efltk::Slider::new(&efltk::Frame::new(&row).with_text("Slider"))
                .with_format("%1.2f")
                .with_callback({
                    let sender = sender.clone();
                    move |wgt| {
                        if wgt.focus() {
                            sender.send(wgt.value()).unwrap();
                        }
                    }
                })
                .with_icon("home"),
            efltk::Spinner::new(&efltk::Frame::new(&row).with_text("Spinner"))
                .with_range(0.0, 1.0)
                .with_step(0.1)
                .with_format("%1.2f")
                .with_callback({
                    let sender = sender.clone();
                    move |wgt| {
                        if wgt.focus() {
                            sender.send(wgt.value()).unwrap();
                        }
                    }
                }),
        )
    }
}

fn main() -> EflResult<()> {
    Ranger::run("Simple", 400, 640)
}
