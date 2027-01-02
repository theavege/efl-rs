use efltk::prelude::*;

const COLS: usize = 24;
const ROWS: usize = 13;

#[derive(Clone, Copy)]
struct Circle {
    x: usize,
    y: usize,
    radius: f64,
}

pub enum Msg {
    Click(usize, usize),
    SetRadius(f64),
    Undo,
}

#[derive(Default)]
pub struct Model {
    circles: Vec<Circle>,
    selected: Option<usize>,
    radius: f64,
}

pub struct CircleDrawer {
    cells: Vec<efltk::Button>,
    radius: efltk::Spinner,
    selection: efltk::Label,
    undo: efltk::Button,
}

impl Component for CircleDrawer {
    type Event = Msg;
    type State = Model;

    fn update(&self, model: &Self::State) {
        self.radius.update(if model.radius == 0.0 {
            2.0
        } else {
            model.radius
        });
        self.undo.set_disabled(model.circles.is_empty());
        self.selection.set_text(
            &model
                .selected
                .map(|index| format!("Circle {} selected", index + 1))
                .unwrap_or_else(|| "Click the canvas to draw a circle".to_string()),
        );

        for y in 0..ROWS {
            for x in 0..COLS {
                let mark = model
                    .circles
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(index, circle)| {
                        let dx = x as f64 - circle.x as f64;
                        let dy = (y as f64 - circle.y as f64) * 1.4;
                        let distance = (dx * dx + dy * dy).sqrt();
                        ((distance - circle.radius).abs() <= 0.75).then_some(
                            if model.selected == Some(index) {
                                "●"
                            } else {
                                "○"
                            },
                        )
                    })
                    .unwrap_or("");
                self.cells[y * COLS + x].set_text(mark);
            }
        }
    }

    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::Click(x, y) => {
                let selected =
                    model
                        .circles
                        .iter()
                        .enumerate()
                        .rev()
                        .find_map(|(index, circle)| {
                            let dx = x as f64 - circle.x as f64;
                            let dy = (y as f64 - circle.y as f64) * 1.4;
                            ((dx * dx + dy * dy).sqrt() <= circle.radius).then_some(index)
                        });
                if let Some(index) = selected {
                    model.selected = Some(index);
                    model.radius = model.circles[index].radius;
                } else {
                    let radius = if model.radius == 0.0 {
                        2.0
                    } else {
                        model.radius
                    };
                    model.circles.push(Circle { x, y, radius });
                    model.selected = Some(model.circles.len() - 1);
                }
            }
            Msg::SetRadius(radius) => {
                model.radius = radius.clamp(1.0, 8.0);
                if let Some(index) = model.selected
                    && let Some(circle) = model.circles.get_mut(index)
                {
                    circle.radius = model.radius;
                }
            }
            Msg::Undo => {
                model.circles.pop();
                model.selected = model.circles.len().checked_sub(1);
                if let Some(index) = model.selected {
                    model.radius = model.circles[index].radius;
                } else {
                    model.radius = 0.0;
                }
            }
        }
        true
    }

    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let column = efltk::Box::new(prt).with_padding(8);
        let controls = efltk::Box::new(&column).with_horizontal(true);
        efltk::Label::new(&controls).with_text("Radius:");
        let radius = efltk::Spinner::new(&controls)
            .with_range(1.0, 8.0)
            .with_step(0.5)
            .with_value(2.0)
            .with_format("%.1f")
            .with_callback({
                let sender = sender.clone();
                move |widget| {
                    sender.send(Msg::SetRadius(widget.value())).unwrap();
                }
            });
        let selection = efltk::Label::new(&controls).with_text("");
        let undo = efltk::Button::new(&controls)
            .with_text("Undo")
            .with_disabled(true)
            .with_callback({
                let sender = sender.clone();
                move |_| sender.send(Msg::Undo).unwrap()
            });

        let canvas = efltk::Table::new(&column)
            .with_homogeneous(true)
            .with_padding(0);
        let mut cells = Vec::with_capacity(COLS * ROWS);
        for y in 0..ROWS {
            for x in 0..COLS {
                let cell = efltk::Button::new(&canvas)
                    .with_size(22, 22)
                    .with_callback({
                        let sender = sender.clone();
                        move |_| sender.send(Msg::Click(x, y)).unwrap()
                    });
                canvas.pack(&cell, x as i32, y as i32, 1, 1);
                cells.push(cell);
            }
        }

        Self {
            cells,
            radius,
            selection,
            undo,
        }
    }
}

fn main() -> EflResult<()> {
    CircleDrawer::run("Circle Drawer", 720, 440)
}
