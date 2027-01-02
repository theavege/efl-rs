mod models {
    #[derive(Default, Clone, PartialEq, Eq)]
    pub struct Name {
        pub first: String,
        pub last: String,
    }

    impl Name {
        pub fn full(&self) -> String {
            format!(
                "{}, {}",
                self.last.to_uppercase(),
                self.first.to_uppercase()
            )
        }
    }

    pub struct Model {
        pub names: Vec<Name>,
        pub prefix: String,
        pub first: String,
        pub last: String,
        pub selected: Option<String>,
    }

    impl Model {
        pub fn select(&mut self, full_name: &str) {
            if let Some(name) = self.names.iter().find(|name| name.full() == full_name) {
                self.first.clone_from(&name.first);
                self.last.clone_from(&name.last);
                self.selected = Some(full_name.to_string());
            }
        }

        pub fn filtered(&self) -> Vec<String> {
            let mut result: Vec<String> = self
                .names
                .iter()
                .filter(|n| {
                    if self.prefix.is_empty() {
                        true
                    } else {
                        n.last
                            .to_uppercase()
                            .starts_with(&self.prefix.to_uppercase())
                    }
                })
                .map(|n| n.full())
                .collect();
            result.sort();
            result
        }

        pub fn create(&mut self) {
            if self.first.is_empty() || self.last.is_empty() {
                return;
            }
            let name = Name {
                first: self.first.clone(),
                last: self.last.clone(),
            };
            if !self
                .names
                .iter()
                .any(|existing| existing.full() == name.full())
            {
                self.names.push(name);
                self.names.sort_by_key(Name::full);
                self.first.clear();
                self.last.clear();
                self.selected = None;
            }
        }

        pub fn update_selected(&mut self) {
            if self.first.is_empty() || self.last.is_empty() {
                return;
            }
            let Some(index) = self
                .selected
                .as_deref()
                .and_then(|selected| self.names.iter().position(|name| name.full() == selected))
            else {
                return;
            };

            let name = Name {
                first: self.first.clone(),
                last: self.last.clone(),
            };
            if self
                .names
                .iter()
                .enumerate()
                .any(|(other, existing)| other != index && existing.full() == name.full())
            {
                return;
            }

            let full_name = name.full();
            self.names[index] = name;
            self.names.sort_by_key(Name::full);
            self.selected = Some(full_name);
        }

        pub fn delete_selected(&mut self) {
            let Some(index) = self
                .selected
                .as_deref()
                .and_then(|selected| self.names.iter().position(|name| name.full() == selected))
            else {
                return;
            };
            self.names.remove(index);
            self.selected = None;
            self.first.clear();
            self.last.clear();
        }

        pub fn find_index(&self, name: &str) -> Option<usize> {
            self.filtered().iter().position(|n| n == name)
        }
    }

    impl Default for Model {
        fn default() -> Self {
            Self {
                names: vec![
                    Name {
                        first: "Hans".into(),
                        last: "Emil".into(),
                    },
                    Name {
                        first: "Max".into(),
                        last: "Mustermann".into(),
                    },
                    Name {
                        first: "Roman".into(),
                        last: "Tisch".into(),
                    },
                    Name {
                        first: "Peter".into(),
                        last: "Müller".into(),
                    },
                    Name {
                        first: "Heinrich".into(),
                        last: "Heine".into(),
                    },
                ],
                prefix: String::new(),
                first: String::new(),
                last: String::new(),
                selected: None,
            }
        }
    }
}

pub enum Msg {
    SetPrefix(String),
    SetFirst(String),
    SetLast(String),
    Select(String),
    Create,
    Update,
    Delete,
}

use efltk::prelude::*;

pub struct Crud {
    prefix_entry: efltk::Entry,
    first_entry: efltk::Entry,
    last_entry: efltk::Entry,
    list: efltk::List,
    create_btn: efltk::Button,
    update_btn: efltk::Button,
    delete_btn: efltk::Button,
}

impl Component for Crud {
    type Event = Msg;
    type State = models::Model;

    fn update(&self, model: &Self::State) {
        self.prefix_entry.set_text(&model.prefix);
        self.first_entry.set_text(&model.first);
        self.last_entry.set_text(&model.last);

        self.list.clear();
        for name in &model.filtered() {
            self.list.add(name);
        }

        if let Some(ref selected) = model.selected
            && let Some(index) = model.find_index(selected)
        {
            self.list.set_value(index as i32);
        }

        self.create_btn
            .set_disabled(model.first.is_empty() || model.last.is_empty());
        let has_selection = model.selected.is_some();
        self.update_btn.set_disabled(!has_selection);
        self.delete_btn.set_disabled(!has_selection);
    }

    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::SetPrefix(value) => {
                model.prefix = value;
                model.selected = None;
            }
            Msg::SetFirst(value) => {
                model.first = value;
            }
            Msg::SetLast(value) => {
                model.last = value;
            }
            Msg::Select(name) => model.select(&name),
            Msg::Create => model.create(),
            Msg::Update => model.update_selected(),
            Msg::Delete => model.delete_selected(),
        }
        true
    }

    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let col = efltk::Box::new(prt).with_horizontal(false);
        let rows = [
            efltk::Box::new(&col).with_horizontal(true),
            efltk::Box::new(&col).with_horizontal(true),
            efltk::Box::new(&col).with_horizontal(true),
            efltk::Box::new(&col).with_horizontal(true),
        ];
        efltk::Label::new(&rows[0]).with_text("Filter prefix: ");
        let prefix_entry = efltk::Entry::new(&rows[0]).with_callback({
            let sender = sender.clone();
            move |wgt| {
                sender.send(Msg::SetPrefix(wgt.value())).unwrap();
            }
        });
        efltk::Label::new(&rows[1]).with_text("Name: ");
        let first_entry = efltk::Entry::new(&rows[1]).with_callback({
            let sender = sender.clone();
            move |wgt| {
                sender.send(Msg::SetFirst(wgt.value())).unwrap();
            }
        });
        efltk::Label::new(&rows[2]).with_text("Surname: ");
        let last_entry = efltk::Entry::new(&rows[2]).with_callback({
            let sender = sender.clone();
            move |wgt| {
                sender.send(Msg::SetLast(wgt.value())).unwrap();
            }
        });
        let list = efltk::List::new(&col)
            .with_weight(true, true)
            .with_callback({
                let sender = sender.clone();
                move |wgt| {
                    sender.send(Msg::Select(wgt.selected().text())).unwrap();
                }
            });
        let create_btn = efltk::Button::new(&rows[3])
            .with_text("Create")
            .with_callback({
                let sender = sender.clone();
                move |_| {
                    sender.send(Msg::Create).unwrap();
                }
            });

        let update_btn = efltk::Button::new(&rows[3])
            .with_text("Update")
            .with_disabled(true)
            .with_callback({
                let sender = sender.clone();
                move |_| {
                    sender.send(Msg::Update).unwrap();
                }
            });

        let delete_btn = efltk::Button::new(&rows[3])
            .with_text("Delete")
            .with_disabled(true)
            .with_callback({
                let sender = sender.clone();
                move |_| {
                    sender.send(Msg::Delete).unwrap();
                }
            });
        Self {
            prefix_entry,
            first_entry,
            last_entry,
            list,
            create_btn,
            update_btn,
            delete_btn,
        }
    }
}

fn main() -> EflResult<()> {
    Crud::run("Simple", 400, 640)
}

#[cfg(test)]
mod tests {
    use super::models::Model;

    #[test]
    fn selecting_a_person_populates_fields_and_allows_renaming() {
        let mut model = Model::default();
        model.select("EMIL, HANS");

        assert_eq!(model.first, "Hans");
        assert_eq!(model.last, "Emil");
        model.first = "Hans Updated".to_string();
        model.update_selected();

        assert!(
            model
                .names
                .iter()
                .any(|name| name.full() == "EMIL, HANS UPDATED")
        );
        assert_eq!(model.selected.as_deref(), Some("EMIL, HANS UPDATED"));
    }

    #[test]
    fn updating_to_another_person_does_not_create_a_duplicate() {
        let mut model = Model::default();
        model.select("EMIL, HANS");
        model.first = "Max".to_string();
        model.last = "Mustermann".to_string();

        model.update_selected();

        assert_eq!(
            model
                .names
                .iter()
                .filter(|name| name.full() == "MUSTERMANN, MAX")
                .count(),
            1
        );
        assert_eq!(model.selected.as_deref(), Some("EMIL, HANS"));
    }
}
