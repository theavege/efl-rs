mod models {
    #[derive(Debug, Default)]
    pub struct Model {
        pub cel: Option<f64>,
        pub far: Option<f64>,
    }

    impl Model {
        pub fn set_cel(&mut self, value: f64) {
            self.far = Some((value * 9.0 / 5.0) + 32.0);
            self.cel = None;
        }

        pub fn set_far(&mut self, value: f64) {
            self.cel = Some((value - 32.0) * 5.0 / 9.0);
            self.far = None;
        }
    }
}

pub enum Msg {
    Cel(f64),
    Far(f64),
}

use efltk::prelude::*;

pub struct Converter(efltk::Entry, efltk::Entry);

impl Component for Converter {
    type Event = Msg;
    type State = models::Model;
    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::Cel(value) => model.set_cel(value),
            Msg::Far(value) => model.set_far(value),
        };
        true
    }
    fn update(&self, model: &Self::State) {
        if let Some(value) = model.cel {
            self.0.update(&value.to_string());
        }
        if let Some(value) = model.far {
            self.1.update(&value.to_string());
        }
    }
    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let row = efltk::Box::new(prt)
            .with_homogeneous(true)
            .with_horizontal(true);
        Self(
            efltk::Entry::new(&efltk::Frame::new(&row).with_text("Celsius"))
                .with_tooltip("Entry")
                .with_text("0")
                .with_editable(true)
                .with_callback({
                    let sender = sender.clone();
                    move |wgt| {
                        if wgt.focus() {
                            let value = wgt.value().parse::<f64>().unwrap_or_default();
                            sender.send(Msg::Cel(value)).unwrap();
                        }
                    }
                }),
            efltk::Entry::new(&efltk::Frame::new(&row).with_text("Fahrenheit"))
                .with_tooltip("Entry")
                .with_text("0")
                .with_editable(true)
                .with_callback({
                    let sender = sender.clone();
                    move |wgt| {
                        if wgt.focus() {
                            let value = wgt.value().parse::<f64>().unwrap_or_default();
                            sender.send(Msg::Far(value)).unwrap();
                        }
                    }
                }),
        )
    }
}

fn main() -> EflResult<()> {
    Converter::run("Simple", 400, 640)
}
