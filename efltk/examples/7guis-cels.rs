use efltk::prelude::*;

const COLS: usize = 8;
const ROWS: usize = 16;

#[derive(Clone, Copy)]
enum Token {
    Number(f64),
    Reference(usize),
    Add,
    Subtract,
    Multiply,
    Divide,
    Open,
    Close,
}

pub enum Msg {
    Select(usize),
    Formula(String),
}

pub struct Model {
    cells: Vec<String>,
    selected: usize,
    formula: String,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            cells: vec![String::new(); COLS * ROWS],
            selected: 0,
            formula: String::new(),
        }
    }
}

pub struct Cells {
    formula: efltk::Entry,
    address: efltk::Label,
    cells: Vec<efltk::Button>,
}

impl Component for Cells {
    type Event = Msg;
    type State = Model;

    fn update(&self, model: &Self::State) {
        self.address
            .set_text(&cell_address(model.selected % COLS, model.selected / COLS));
        self.formula.update(&model.formula);
        for (index, widget) in self.cells.iter().enumerate() {
            let value = cell_value(index, &model.cells, &mut vec![false; model.cells.len()]);
            let display = match value {
                Ok(_) if model.cells[index].is_empty() => String::new(),
                Ok(value) => format_number(value),
                Err(_) => "#ERR".to_string(),
            };
            widget.set_text(&display);
        }
    }

    fn handle(msg: Self::Event, model: &mut Self::State, _: Sender<Self::Event>) -> bool {
        match msg {
            Msg::Select(index) if index < model.cells.len() => {
                model.selected = index;
                model.formula.clone_from(&model.cells[index]);
            }
            Msg::Formula(value) => {
                model.cells[model.selected] = value.clone();
                model.formula = value;
            }
            Msg::Select(_) => {}
        }
        true
    }

    fn new(prt: &impl ContainerExt, sender: Sender<Self::Event>) -> Self {
        let column = efltk::Box::new(prt).with_padding(8);
        let formula_row = efltk::Box::new(&column).with_horizontal(true);
        efltk::Label::new(&formula_row).with_text("Cell:");
        let address = efltk::Label::new(&formula_row)
            .with_text("A1")
            .with_size(50, -1);
        efltk::Label::new(&formula_row).with_text("Formula:");
        let formula = efltk::Entry::new(&formula_row).with_callback({
            let sender = sender.clone();
            move |widget| sender.send(Msg::Formula(widget.value())).unwrap()
        });

        let table = efltk::Table::new(&column)
            .with_homogeneous(true)
            .with_padding(1);
        for col in 0..=COLS {
            let header = if col == 0 {
                String::new()
            } else {
                column_name(col - 1)
            };
            table.pack(
                &efltk::Label::new(&table)
                    .with_text(&header)
                    .with_size(70, 28),
                col as i32,
                0,
                1,
                1,
            );
        }

        let mut cells = Vec::with_capacity(COLS * ROWS);
        for row in 0..ROWS {
            table.pack(
                &efltk::Label::new(&table)
                    .with_text(&(row + 1).to_string())
                    .with_size(38, 28),
                0,
                (row + 1) as i32,
                1,
                1,
            );
            for col in 0..COLS {
                let index = row * COLS + col;
                let widget = efltk::Button::new(&table).with_size(70, 28).with_callback({
                    let sender = sender.clone();
                    move |_| sender.send(Msg::Select(index)).unwrap()
                });
                table.pack(&widget, (col + 1) as i32, (row + 1) as i32, 1, 1);
                cells.push(widget);
            }
        }

        Self {
            formula,
            address,
            cells,
        }
    }
}

fn column_name(mut col: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, (b'A' + (col % 26) as u8) as char);
        if col < 26 {
            break;
        }
        col = col / 26 - 1;
    }
    name
}

fn cell_address(col: usize, row: usize) -> String {
    format!("{}{}", column_name(col), row + 1)
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.4}")
    }
}

fn cell_value(index: usize, cells: &[String], visiting: &mut [bool]) -> Result<f64, String> {
    if visiting[index] {
        return Err("cyclic formula".to_string());
    }
    let raw = cells[index].trim();
    if raw.is_empty() {
        return Ok(0.0);
    }
    if !raw.starts_with('=') {
        return raw.parse::<f64>().map_err(|_| "invalid number".to_string());
    }

    visiting[index] = true;
    let result = tokenize(&raw[1..]).and_then(|tokens| {
        let mut cursor = 0;
        let value = expression(&tokens, &mut cursor, cells, visiting)?;
        if cursor == tokens.len() {
            Ok(value)
        } else {
            Err("unexpected token".to_string())
        }
    });
    visiting[index] = false;
    result
}

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut cursor = 0;
    while cursor < chars.len() {
        let ch = chars[cursor];
        if ch.is_whitespace() {
            cursor += 1;
        } else if ch.is_ascii_digit() || ch == '.' {
            let start = cursor;
            cursor += 1;
            while cursor < chars.len() && (chars[cursor].is_ascii_digit() || chars[cursor] == '.') {
                cursor += 1;
            }
            let value: String = chars[start..cursor].iter().collect();
            tokens.push(Token::Number(
                value.parse().map_err(|_| "invalid number".to_string())?,
            ));
        } else if ch.is_ascii_alphabetic() {
            let start = cursor;
            while cursor < chars.len() && chars[cursor].is_ascii_alphabetic() {
                cursor += 1;
            }
            let letters: String = chars[start..cursor].iter().collect();
            let mut col = 0usize;
            for letter in letters.chars() {
                col = col * 26 + (letter.to_ascii_uppercase() as usize - 'A' as usize + 1);
            }
            let row_start = cursor;
            while cursor < chars.len() && chars[cursor].is_ascii_digit() {
                cursor += 1;
            }
            if row_start == cursor {
                return Err("expected row number".to_string());
            }
            let row: String = chars[row_start..cursor].iter().collect();
            let row = row
                .parse::<usize>()
                .map_err(|_| "invalid row".to_string())?;
            if col == 0 || row == 0 || col > COLS || row > ROWS {
                return Err("cell reference out of range".to_string());
            }
            tokens.push(Token::Reference((row - 1) * COLS + col - 1));
        } else {
            tokens.push(match ch {
                '+' => Token::Add,
                '-' => Token::Subtract,
                '*' => Token::Multiply,
                '/' => Token::Divide,
                '(' => Token::Open,
                ')' => Token::Close,
                _ => return Err("invalid character".to_string()),
            });
            cursor += 1;
        }
    }
    Ok(tokens)
}

fn expression(
    tokens: &[Token],
    cursor: &mut usize,
    cells: &[String],
    visiting: &mut [bool],
) -> Result<f64, String> {
    let mut value = term(tokens, cursor, cells, visiting)?;
    loop {
        match tokens.get(*cursor) {
            Some(Token::Add) => {
                *cursor += 1;
                value += term(tokens, cursor, cells, visiting)?;
            }
            Some(Token::Subtract) => {
                *cursor += 1;
                value -= term(tokens, cursor, cells, visiting)?;
            }
            _ => return Ok(value),
        }
    }
}

fn term(
    tokens: &[Token],
    cursor: &mut usize,
    cells: &[String],
    visiting: &mut [bool],
) -> Result<f64, String> {
    let mut value = factor(tokens, cursor, cells, visiting)?;
    loop {
        match tokens.get(*cursor) {
            Some(Token::Multiply) => {
                *cursor += 1;
                value *= factor(tokens, cursor, cells, visiting)?;
            }
            Some(Token::Divide) => {
                *cursor += 1;
                let divisor = factor(tokens, cursor, cells, visiting)?;
                if divisor == 0.0 {
                    return Err("division by zero".to_string());
                }
                value /= divisor;
            }
            _ => return Ok(value),
        }
    }
}

fn factor(
    tokens: &[Token],
    cursor: &mut usize,
    cells: &[String],
    visiting: &mut [bool],
) -> Result<f64, String> {
    let token = tokens
        .get(*cursor)
        .copied()
        .ok_or_else(|| "expected value".to_string())?;
    *cursor += 1;
    match token {
        Token::Number(value) => Ok(value),
        Token::Reference(index) => cell_value(index, cells, visiting),
        Token::Subtract => Ok(-factor(tokens, cursor, cells, visiting)?),
        Token::Open => {
            let value = expression(tokens, cursor, cells, visiting)?;
            if !matches!(tokens.get(*cursor), Some(Token::Close)) {
                return Err("expected closing parenthesis".to_string());
            }
            *cursor += 1;
            Ok(value)
        }
        _ => Err("expected value".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_resolve_references_with_operator_precedence() {
        let cells = vec!["2".to_string(), "3".to_string(), "=A1+B1*2".to_string()];
        assert_eq!(
            cell_value(2, &cells, &mut vec![false; cells.len()]).unwrap(),
            8.0
        );
    }

    #[test]
    fn cyclic_references_are_reported_as_errors() {
        let cells = vec!["=B1".to_string(), "=A1".to_string()];
        assert!(cell_value(0, &cells, &mut vec![false; cells.len()]).is_err());
    }
}

fn main() -> EflResult<()> {
    Cells::run("Cells", 760, 620)
}
