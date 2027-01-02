use efltk::prelude::*;

pub struct Selector(efltk::List, efltk::Button, efltk::Radio);

impl Component for Selector {
    type Event = (i32, String);
    type State = (i32, String);
    fn update(&self, model: &Self::State) {
        self.0.update(model.0);
        self.1.set_text(&model.1);
        self.2.update(model.0);
    }
    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        *model = msg;
        true
    }
    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let items = [
            "home",
            "close",
            "folder",
            "apps",
            "arrow_up",
            "chat",
            "clock",
            "delete",
            "refresh",
            "file",
            "dialog-info",
        ];
        let col = efltk::Box::new(prt);
        let lst = efltk::List::new(&efltk::Box::new(&col).with_size(-1, 90))
            .with_tooltip("List")
            .with_items(&items)
            .with_callback({
                let sender = sender.clone();
                move |wgt| {
                    sender.send((wgt.value(), wgt.selected().text())).unwrap();
                }
            });
        efltk::Separator::new(&col);
        let btn = efltk::Button::with_menu(
            &col,
            efltk::Menu::popup(&col).with_items(&items).with_callback({
                let sender = sender.clone();
                move |wgt| {
                    sender.send((wgt.value(), wgt.selected().text())).unwrap();
                }
            }),
        );
        efltk::Separator::new(&col);
        let rdo = efltk::Radio::from_items(&col, &items, {
            let sender = sender.clone();
            move |wgt| {
                sender
                    .send((wgt.value(), items[wgt.value() as usize].to_string()))
                    .unwrap();
            }
        });
        Self(lst, btn, rdo)
    }
}

fn main() -> EflResult<()> {
    Selector::run("Simple", 400, 640)
}
