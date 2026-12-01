use chrono::{Datelike, Local, NaiveDate};
use efltk::prelude::*;
use std::{cell::Cell, cell::RefCell, rc::Rc};

pub enum Msg {
    FlightType(bool),
    Book(Option<NaiveDate>, Option<NaiveDate>),
}

#[derive(Default)]
pub struct Model {
    return_flight: bool,
    status: String,
}

pub struct FlightBooker {
    flight_type: efltk::Radio,
    return_calendar: Rc<RefCell<efltk::Calendar>>,
    status: efltk::Label,
}

impl Component for FlightBooker {
    type Event = Msg;
    type State = Model;

    fn update(&self, model: &Self::State) {
        self.flight_type.update(i32::from(model.return_flight));
        self.return_calendar
            .borrow()
            .set_disabled(!model.return_flight);
        self.status.set_text(&model.status);
    }

    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::FlightType(return_flight) => {
                model.return_flight = return_flight;
                model.status.clear();
            }
            Msg::Book(start, end) => {
                let today = Local::now().date_naive();
                model.status = match (start, end, model.return_flight) {
                    (None, _, _) => "Could not read the departure date.".to_string(),
                    (Some(start), _, _) if start < today => {
                        "Departure must be today or later.".to_string()
                    }
                    (Some(start), _, false) => {
                        format!("Booked a one-way flight on {}.", start.format("%Y-%m-%d"))
                    }
                    (Some(_), None, true) => "Could not read the return date.".to_string(),
                    (Some(start), Some(end), true) if end < start => {
                        "Return date must be on or after departure.".to_string()
                    }
                    (Some(start), Some(end), true) => format!(
                        "Booked a return flight: {} to {}.",
                        start.format("%Y-%m-%d"),
                        end.format("%Y-%m-%d")
                    ),
                };
            }
        }
        true
    }

    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let today = Local::now().date_naive();
        let controls = efltk::Box::new(prt).with_horizontal(true);
        let return_flight = Rc::new(Cell::new(false));
        let flight_type = efltk::Radio::from_items(&controls, &["One-way", "Return"], {
            let sender = sender.clone();
            let return_flight = Rc::clone(&return_flight);
            move |widget| {
                let is_return = widget.value() == 1;
                return_flight.set(is_return);
                sender.send(Msg::FlightType(is_return)).unwrap();
            }
        });

        let calendars = efltk::Box::new(prt).with_horizontal(true);
        let departure_column = efltk::Box::new(&calendars);
        efltk::Label::new(&departure_column).with_text("Departure");
        let departure = Rc::new(RefCell::new(efltk::Calendar::new(&departure_column)));
        departure.borrow().set_value(calendar_date(today));
        let return_column = efltk::Box::new(&calendars);
        efltk::Label::new(&return_column).with_text("Return");
        let return_calendar = Rc::new(RefCell::new(efltk::Calendar::new(&return_column)));
        return_calendar.borrow().set_value(calendar_date(today));

        let status = efltk::Label::new(prt).with_text("");
        efltk::Button::new(prt).with_text("Book").with_callback({
            let sender = sender.clone();
            let departure = Rc::clone(&departure);
            let return_calendar = Rc::clone(&return_calendar);
            let return_flight = Rc::clone(&return_flight);

            move |_| {
                let start = date_from_calendar(departure.borrow().value());
                let end = date_from_calendar(return_calendar.borrow().value());
                sender
                    .send(Msg::Book(
                        start,
                        return_flight.get().then_some(end).flatten(),
                    ))
                    .unwrap();
            }
        });

        Self {
            flight_type,
            return_calendar,
            status,
        }
    }
}

fn calendar_date(date: NaiveDate) -> efltk::Tm {
    efltk::Tm {
        mday: date.day() as i32,
        mon: date.month0() as i32,
        year: date.year() - 1900,
        ..Default::default()
    }
}

fn date_from_calendar(value: efltk::Tm) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(value.year + 1900, (value.mon + 1) as u32, value.mday as u32)
}

fn main() -> EflResult<()> {
    FlightBooker::run("Flight Booker", 680, 420)
}
