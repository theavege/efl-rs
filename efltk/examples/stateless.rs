#![forbid(unsafe_code)]

use efltk::prelude::*;

fn main() -> EflResult<()> {
    run_with_guard(|| {
        let win = efltk::Window::new("Main", "My first efltk app").with_min_size(320, 160);

        efltk::Box::new(&win).with_padding(12).inside(|column| {
            let message = efltk::Label::new(column).with_text("Welcome to efltk!");
            efltk::Button::new(column)
                .with_text("Click me")
                .with_callback(move |_| message.set_text("The callback updated this label."));
        });

        (win, efltk::Timer::new(1.0, || false))
    })
}
