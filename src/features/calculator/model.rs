// WHAT THIS FILE DOES: Defines the shapes of all the calculator's data — the
// operators, the possible user actions, a saved history entry, and the one
// struct that remembers everything about the calculator at this moment.
// This file is pure Rust with zero GPUI imports, so it can be tested headlessly.

// The four math operations the calculator supports. Each variant also knows its
// pretty display symbol (note: these use the nice ×, ÷ and − characters, not the
// plain *, / and - keys).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operator {
    // Returns the symbol we show on screen and in the history list.
    pub fn symbol(&self) -> &'static str {
        match self {
            Operator::Add => "+",
            Operator::Subtract => "\u{2212}", // the minus sign character −
            Operator::Multiply => "\u{00D7}", // the multiply sign character ×
            Operator::Divide => "\u{00F7}",   // the divide sign character ÷
        }
    }
}

// Every single thing the user can do, unified into one list. The view layer turns
// button clicks and key presses into one of these, and the service layer decides
// what each one means.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CalcInput {
    Digit(char),    // a number key, '0' through '9'
    Decimal,        // the '.' key
    Op(Operator),   // +, -, *, or /
    Equals,         // '=' or Enter
    ClearAll,       // 'C' / Escape — wipe everything (history stays)
    ClearEntry,     // 'CE' — wipe only the current number
    Backspace,      // delete the rightmost digit
    ToggleSign,     // '+/-' — flip positive/negative
    Percent,        // '%' — divide the current number by 100
}

// One finished calculation we remember, shown later in the history drawer.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub id: u64,           // a simple counting number that identifies this entry
    pub expression: String, // what was calculated, e.g. "45 × 2"
    pub result: String,     // the answer as text, e.g. "90"
}

// Everything the calculator remembers at this moment. The view owns one of
// these and updates it whenever the user does something.
#[derive(Debug, Clone, PartialEq)]
pub struct CalculatorState {
    // The number currently shown on the big display, as text (starts at "0").
    pub current_display: String,
    // The small line above the display showing the work in progress,
    // e.g. "12 + 8 =".
    pub expression_preview: String,
    // The first number, saved when the user presses an operator like '+'.
    // Empty (None) until an operator is pressed.
    pub first_number: Option<f64>,
    // The operator waiting to happen, saved when the user presses e.g. '+'.
    pub selected_operator: Option<Operator>,
    // True right after pressing an operator or '=' — it means the next digit
    // should start a brand new number instead of appending to the old one.
    pub start_fresh_number: bool,
    // Some non-null text when something went wrong, e.g. "Cannot divide by zero".
    pub error_message: Option<String>,
    // The ID the next history entry will get (just counts up, no UUID needed).
    pub next_history_id: u64,
    // The list of finished calculations, newest ones added at the end.
    pub history: Vec<HistoryEntry>,
}

// A fresh calculator: display shows "0", nothing saved, empty history.
impl Default for CalculatorState {
    fn default() -> Self {
        CalculatorState {
            current_display: "0".to_string(),
            expression_preview: String::new(),
            first_number: None,
            selected_operator: None,
            start_fresh_number: false,
            error_message: None,
            next_history_id: 1,
            history: Vec::new(),
        }
    }
}