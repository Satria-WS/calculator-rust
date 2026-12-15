// WHAT THIS FILE DOES: All of the calculator's math rules and input handling,
// written in pure Rust with zero GPUI imports. Every button press and key press
// becomes a CalcInput that flows through handle_input() below. Because this
// file never touches the GUI, all of it is tested with plain `cargo test`.

use super::model::{CalcInput, CalculatorState, Operator};
use super::repository;
use crate::common::error::CalcError;

// The longest number we allow on screen (15 characters), so the display
// never overflows its box.
const MAX_DISPLAY_LENGTH: usize = 15;

// Turns a number into the text we show on screen. Strips a trailing ".0"
// so 4.0 shows as "4" and 2.5 stays "2.5".
pub fn format_number_for_screen(value: f64) -> String {
    // Guard against broken numbers (not a number, or infinitely large).
    if value.is_nan() || value.is_infinite() {
        return "Error".to_string();
    }

    // Make the plain text version of the number first.
    let plain_text = format!("{}", value);

    // If it ends in ".0", drop that part — nobody likes "4.0" on a calculator.
    if plain_text.ends_with(".0") {
        // Remove the last two characters ("." and "0") from the text.
        let short_text = plain_text[..plain_text.len() - 2].to_string();
        return short_text;
    }

    // Otherwise the text is already clean, so hand it back as is.
    plain_text
}

// Clears the error message and wipes the calculation back to a clean slate
// so the user can start over by typing.
fn reset_after_error(state: &mut CalculatorState) {
    state.error_message = None;
    state.current_display = "0".to_string();
    state.expression_preview = String::new();
    state.first_number = None;
    state.selected_operator = None;
    state.start_fresh_number = false;
}

// Handles a number key like '7'. Any error message clears first, then the
// digit joins the number being typed — with a few guard rails.
fn handle_digit_press(state: &mut CalculatorState, digit: char) {
    // If an error is showing, wipe the slate clean before doing anything else.
    if state.error_message.is_some() {
        reset_after_error(state);
    }

    // Right after an operator or '=' we must start a brand new number,
    // so the digit replaces whatever is on screen.
    if state.start_fresh_number {
        state.current_display = digit.to_string();
        state.start_fresh_number = false;
        return;
    }

    // Don't let the number grow past the display limit.
    if state.current_display.len() >= MAX_DISPLAY_LENGTH {
        return;
    }

    // If the screen shows just "0", replace it — typing 0 0 7 should give 7.
    if state.current_display == "0" {
        state.current_display = digit.to_string();
        return;
    }

    // Otherwise simply add the digit to the end of the number.
    state.current_display.push(digit);
}

// Handles the '.' key. A number may only have one decimal point, and a
// decimal press always starts (or continues) a fresh number.
fn handle_decimal_press(state: &mut CalculatorState) {
    // Clear any error so the user can try again.
    if state.error_message.is_some() {
        reset_after_error(state);
    }

    // Right after an operator or '=', a decimal press starts "0.".
    if state.start_fresh_number {
        state.current_display = "0.".to_string();
        state.start_fresh_number = false;
        return;
    }

    // If there is already a '.' on screen, ignore this press — no "1.2.3".
    if state.current_display.contains('.') {
        return;
    }

    // Otherwise add the dot to the end of the number.
    state.current_display.push('.');
}

// Does the actual math for two numbers and one operator. Dividing by zero
// is the one case that can fail, and it fails gracefully.
fn calculate_two_numbers(
    first: f64,
    second: f64,
    operator: Operator,
) -> Result<f64, CalcError> {
    // Division is the only operation with a "bad input" case.
    if operator == Operator::Divide && second == 0.0 {
        return Err(CalcError::DivisionByZero);
    }

    // Pick the right math based on the operator and hand back the answer.
    match operator {
        Operator::Add => Ok(first + second),
        Operator::Subtract => Ok(first - second),
        Operator::Multiply => Ok(first * second),
        Operator::Divide => Ok(first / second),
    }
}

// Handles a math operator key (+, -, *, /). Three situations to cover:
// two operators in a row (just swap), chaining (finish the pending math),
// or a plain new calculation.
fn handle_operator_press(state: &mut CalculatorState, next_operator: Operator) {
    // While an error is showing, ignore operator presses until the user types.
    if state.error_message.is_some() {
        return;
    }

    // Situation 1: the user pressed two operators in a row (like + then ×).
    // Nothing to calculate — just swap the waiting operator.
    if state.start_fresh_number && state.selected_operator.is_some() {
        // Remember the first number's text for the preview line.
        let first_number = state.first_number.unwrap_or(0.0);
        let first_text = format_number_for_screen(first_number);

        // Swap in the new operator and show it in the preview.
        state.selected_operator = Some(next_operator);
        state.expression_preview = format!("{} {} ", first_text, next_operator.symbol());
        return;
    }

    // Read the number currently on screen (a bad parse falls back to 0).
    let screen_number = state.current_display.parse::<f64>().unwrap_or(0.0);

    // Which number should become the "first number" for the next step?
    let mut first_value = screen_number;

    // Situation 2: there is a pending operation (like "5 + 3" with + waiting).
    // Finish that math first so chained input works: 5 + 3 × 2 = 16.
    let pending_answer = match calculate_two_numbers(
        state.first_number.unwrap_or(0.0),
        screen_number,
        state.selected_operator.unwrap_or(Operator::Add),
    ) {
        Ok(answer) => Some(answer),
        Err(problem) => {
            // The pending math failed (like dividing by zero): show the error.
            state.error_message = Some(problem.to_user_message());
            state.first_number = None;
            state.selected_operator = None;
            state.expression_preview = String::new();
            return;
        }
    };

    // If the pending math succeeded, the answer becomes the new first number.
    if let Some(answer) = pending_answer {
        first_value = answer;
        state.current_display = format_number_for_screen(answer);
    }

    // Save everything for the next key press.
    state.first_number = Some(first_value);
    state.selected_operator = Some(next_operator);
    state.start_fresh_number = true;

    // Show the work so far in the small preview line, e.g. "16 × ".
    let first_text = format_number_for_screen(first_value);
    state.expression_preview = format!("{} {} ", first_text, next_operator.symbol());
}

// Handles '=' or Enter. Finishes any pending operation, shows the answer,
// remembers the equation in history, or shows an error message.
fn handle_equals_press(state: &mut CalculatorState) {
    // While an error is showing, '=' does nothing until the user types again.
    if state.error_message.is_some() {
        return;
    }

    // Without a waiting operator there is nothing to finish, so do nothing.
    let operator = match state.selected_operator {
        Some(op) => op,
        None => return,
    };
    let first_number = match state.first_number {
        Some(number) => number,
        None => return,
    };

    // Read the second number from the screen (bad text falls back to 0).
    let second_number = state.current_display.parse::<f64>().unwrap_or(0.0);

    // Build the text version of the equation, e.g. "12 + 8".
    let first_text = format_number_for_screen(first_number);
    let second_text = format_number_for_screen(second_number);
    let expression = format!("{} {} {}", first_text, operator.symbol(), second_text);

    // Run the math. If it fails, show the error and keep everything else.
    let answer = match calculate_two_numbers(first_number, second_number, operator) {
        Ok(value) => value,
        Err(problem) => {
            state.error_message = Some(problem.to_user_message());
            return;
        }
    };

    // Show the finished equation in the preview line, e.g. "12 + 8 =".
    state.expression_preview = format!("{} =", expression);

    // Put the answer on the big display.
    state.current_display = format_number_for_screen(answer);

    // Remember this calculation in the history list.
    let answer_text = format_number_for_screen(answer);
    repository::add_history_entry(state, expression, answer_text);

    // The calculation is done, so the next digit starts a fresh number.
    state.first_number = None;
    state.selected_operator = None;
    state.start_fresh_number = true;
}

// 'C' button: wipes the calculator back to a clean slate, but the history
// list stays exactly as it was.
fn clear_everything(state: &mut CalculatorState) {
    state.current_display = "0".to_string();
    state.expression_preview = String::new();
    state.first_number = None;
    state.selected_operator = None;
    state.start_fresh_number = false;
    state.error_message = None;
}

// 'CE' button: clears only the number being typed, leaving the saved
// first number and operator so the calculation can continue.
fn clear_current_entry(state: &mut CalculatorState) {
    state.current_display = "0".to_string();
    state.error_message = None;
}

// Backspace: deletes the last character of the number on screen.
// If nothing meaningful is left, fall back to "0".
fn handle_backspace(state: &mut CalculatorState) {
    // While an error is showing, just clear it — no character to delete.
    if state.error_message.is_some() {
        reset_after_error(state);
        return;
    }

    // Make a copy of the text and remove its last character.
    let mut short_text = state.current_display.clone();
    short_text.pop();

    // If nothing (or just a minus sign) is left, show "0" instead.
    if short_text.is_empty() || short_text == "-" {
        state.current_display = "0".to_string();
        return;
    }

    // Otherwise show the shortened number.
    state.current_display = short_text;
}

// '+/-' button: flips the sign of the number on screen. Zero stays zero.
fn handle_toggle_sign(state: &mut CalculatorState) {
    // While an error is showing, ignore the button.
    if state.error_message.is_some() {
        return;
    }

    // If the number already starts with a minus, take it away.
    if state.current_display.starts_with('-') {
        let without_sign = state.current_display[1..].to_string();
        state.current_display = without_sign;
        return;
    }

    // Zero has no sign to flip, so ignore it.
    if state.current_display == "0" {
        return;
    }

    // Otherwise put a minus in front of the number.
    state.current_display = format!("-{}", state.current_display);
}

// '%' button: divides the number on screen by 100.
fn handle_percent(state: &mut CalculatorState) {
    // While an error is showing, ignore the button.
    if state.error_message.is_some() {
        return;
    }

    // Read the number (bad text falls back to 0) and divide by 100.
    let screen_number = state.current_display.parse::<f64>().unwrap_or(0.0);
    let smaller_number = screen_number / 100.0;

    // Show the result on screen, ready for the next key press.
    state.current_display = format_number_for_screen(smaller_number);
    state.start_fresh_number = false;
}

// The one doorway every user action goes through. The view layer calls this
// with whatever the user did, and each input type has its own handler above.
pub fn handle_input(state: &mut CalculatorState, input: CalcInput) {
    match input {
        CalcInput::Digit(digit) => handle_digit_press(state, digit),
        CalcInput::Decimal => handle_decimal_press(state),
        CalcInput::Op(operator) => handle_operator_press(state, operator),
        CalcInput::Equals => handle_equals_press(state),
        CalcInput::ClearAll => clear_everything(state),
        CalcInput::ClearEntry => clear_current_entry(state),
        CalcInput::Backspace => handle_backspace(state),
        CalcInput::ToggleSign => handle_toggle_sign(state),
        CalcInput::Percent => handle_percent(state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A tiny helper that feeds a whole list of inputs through handle_input,
    // so each test below reads like a story of key presses.
    fn press(state: &mut CalculatorState, inputs: Vec<CalcInput>) {
        for input in inputs {
            handle_input(state, input);
        }
    }

    // Helper to type the digits of a number, one at a time.
    fn type_number(state: &mut CalculatorState, text: &str) {
        for character in text.chars() {
            handle_input(state, CalcInput::Digit(character));
        }
    }

    // 12 + 8 = 20, and the equation is remembered in history.
    #[test]
    fn basic_addition() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Op(Operator::Add), // start from the clean "0" state
                CalcInput::Digit('1'),
                CalcInput::Digit('2'),
                CalcInput::Op(Operator::Add),
                CalcInput::Digit('8'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "20");
        assert_eq!(state.expression_preview, "12 + 8 =");
        assert_eq!(state.history.len(), 1);
        assert_eq!(state.history[0].expression, "12 + 8");
        assert_eq!(state.history[0].result, "20");
    }

    // Subtraction, multiplication and division all work the same way.
    #[test]
    fn other_operations() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('9'), CalcInput::Op(Operator::Subtract),
            CalcInput::Digit('4'), CalcInput::Equals]);
        assert_eq!(state.current_display, "5");

        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('6'), CalcInput::Op(Operator::Multiply),
            CalcInput::Digit('7'), CalcInput::Equals]);
        assert_eq!(state.current_display, "42");

        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('8'), CalcInput::Op(Operator::Divide),
            CalcInput::Digit('2'), CalcInput::Equals]);
        assert_eq!(state.current_display, "4");
    }

    // Chained input evaluates left to right: 5 + 3 × 2 = 16.
    #[test]
    fn chained_operations_evaluate_in_order() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('5'), CalcInput::Op(Operator::Add),
            CalcInput::Digit('3'), CalcInput::Op(Operator::Multiply),
            CalcInput::Digit('2'), CalcInput::Equals]);
        assert_eq!(state.current_display, "16");
    }

    // Pressing two operators in a row just swaps the operator: 9 + × 2 = 18.
    #[test]
    fn consecutive_operators_replace() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('9'), CalcInput::Op(Operator::Add),
            CalcInput::Op(Operator::Multiply),
            CalcInput::Digit('2'), CalcInput::Equals]);
        assert_eq!(state.current_display, "18");
    }

    // A second decimal point is blocked: typing 1 . 2 . 3 gives "1.23".
    #[test]
    fn decimal_point_is_protected() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('1'), CalcInput::Decimal, CalcInput::Digit('2'),
            CalcInput::Decimal, CalcInput::Digit('3')]);
        assert_eq!(state.current_display, "1.23");
    }

    // Extra leading zeros are ignored: typing 0 0 7 gives "7".
    #[test]
    fn leading_zeros_are_blocked() {
        let mut state = CalculatorState::default();
        type_number(&mut state, "007");
        assert_eq!(state.current_display, "7");
    }

    // Dividing by zero shows an error and the next digit recovers cleanly.
    #[test]
    fn division_by_zero_shows_error_then_recovers() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('8'), CalcInput::Op(Operator::Divide),
            CalcInput::Digit('0'), CalcInput::Equals]);
        assert_eq!(state.error_message, Some("Cannot divide by zero".to_string()));

        // Typing 5 now clears the error and starts a fresh number.
        press(&mut state, vec![CalcInput::Digit('5')]);
        assert_eq!(state.error_message, None);
        assert_eq!(state.current_display, "5");
        assert_eq!(state.first_number, None);
    }

    // Backspace deletes the last digit and never leaves the screen empty.
    #[test]
    fn backspace_deletes_last_digit() {
        let mut state = CalculatorState::default();
        type_number(&mut state, "123");
        handle_input(&mut state, CalcInput::Backspace);
        assert_eq!(state.current_display, "12");

        handle_input(&mut state, CalcInput::Backspace);
        handle_input(&mut state, CalcInput::Backspace);
        assert_eq!(state.current_display, "0");
    }

    // 'CE' clears only the number being typed, not the saved calculation.
    #[test]
    fn clear_entry_keeps_the_pending_calculation() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('4'), CalcInput::Digit('5'),
            CalcInput::Op(Operator::Add),
            CalcInput::Digit('2'), CalcInput::ClearEntry]);
        assert_eq!(state.current_display, "0");
        assert_eq!(state.first_number, Some(45.0));
        assert_eq!(state.selected_operator, Some(Operator::Add));
    }

    // 'C' wipes everything but keeps the history list intact.
    #[test]
    fn clear_all_keeps_history() {
        let mut state = CalculatorState::default();
        press(&mut state, vec![
            CalcInput::Digit('1'), CalcInput::Op(Operator::Add),
            CalcInput::Digit('1'), CalcInput::Equals,
            CalcInput::ClearAll]);
        assert_eq!(state.current_display, "0");
        assert_eq!(state.expression_preview, "");
        assert_eq!(state.first_number, None);
        assert_eq!(state.history.len(), 1);
    }

    // '+/-' flips the sign, and zero has no sign to flip.
    #[test]
    fn toggle_sign_flips_positive_and_negative() {
        let mut state = CalculatorState::default();
        type_number(&mut state, "5");
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "-5");
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "5");

        // Zero stays zero.
        let mut state = CalculatorState::default();
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "0");
    }

    // '%' divides the current number by 100.
    #[test]
    fn percent_divides_by_hundred() {
        let mut state = CalculatorState::default();
        type_number(&mut state, "50");
        handle_input(&mut state, CalcInput::Percent);
        assert_eq!(state.current_display, "0.5");
    }

    // The screen formatter strips trailing ".0" and cleans odd values.
    #[test]
    fn formatting_strips_trailing_zero() {
        assert_eq!(format_number_for_screen(4.0), "4");
        assert_eq!(format_number_for_screen(2.5), "2.5");
        assert_eq!(format_number_for_screen(-3.0), "-3");
        assert_eq!(format_number_for_screen(f64::NAN), "Error");
    }
}