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

// Turns a number into the text we show on screen. Keeps the result at most
// 15 characters long so it never overflows the display box.
pub fn format_number_for_screen(value: f64) -> String {
    // Guard against broken numbers (not a number, or infinitely large).
    if value.is_nan() || value.is_infinite() {
        return "Error".to_string();
    }
    // Negative zero is still zero, so show a plain "0" instead of "-0".
    if value == 0.0 {
        return "0".to_string();
    }
    // Start with the plain text version of the number.
    let mut short_text = format!("{}", value);

    // If it ends in ".0", drop that part — nobody likes "4.0" on a calculator.
    if short_text.ends_with(".0") {
        short_text.truncate(short_text.len() - 2);
    }

    // If it already fits on screen, hand it back as is.
    if short_text.len() <= MAX_DISPLAY_LENGTH {
        return short_text;
    }

    // Tiny numbers keep their digits in scientific form, like "1.2345e-12".
    if value.abs() < 0.000001 {
        return shrink_scientific_number(value);
    }

    // Try a shortened fixed-decimal form first, like "0.3333333333333".
    if let Some(fixed_text) = shrink_fixed_number(value) {
        return fixed_text;
    }

    // Numbers too big or too tiny for fixed text switch to scientific form.
    shrink_scientific_number(value)
}

// Removes needless trailing zeros after a decimal point, plus a bare dot.
// Numbers with no decimal point are left alone so "100" stays "100".
fn trim_extra_zeroes(text: String) -> String {
    if !text.contains('.') {
        return text;
    }

    let mut trimmed = text;
    while trimmed.ends_with('0') {
        trimmed.pop();
    }
    if trimmed.ends_with('.') {
        trimmed.pop();
    }
    trimmed
}

// Tries to shorten a long number with fixed decimals. Returns None when the
// whole-number part cannot fit or a tiny value would round down to zero.
fn shrink_fixed_number(value: f64) -> Option<String> {
    // Measure the sign and whole-number part to see how much room is left.
    let sign_length = if value < 0.0 { 1 } else { 0 };
    let whole_text = format!("{:.0}", value.abs().trunc());
    let used_up = sign_length + whole_text.len();
    // If the whole-number part alone cannot fit, use scientific form instead.
    if used_up > MAX_DISPLAY_LENGTH {
        return None;
    }
    // Leave room for the decimal point, then spend the rest on decimals.
    let mut decimals = if used_up < MAX_DISPLAY_LENGTH {
        MAX_DISPLAY_LENGTH - used_up - 1
    } else {
        0
    };

    // Lower the decimal count until the rounded text fits on screen.
    loop {
        let fixed_text = format!("{:.*}", decimals, value);
        let trimmed = trim_extra_zeroes(fixed_text);
        if trimmed.len() <= MAX_DISPLAY_LENGTH {
            // Do not let a tiny non-zero number turn into plain zero.
            if value != 0.0 && (trimmed == "0" || trimmed == "-0") {
                return None;
            }
            return Some(trimmed);
        }
        if decimals == 0 {
            return None;
        }
        decimals -= 1;
    }
}

// Removes trailing zeros inside the mantissa of a scientific-notation text,
// like turning "1.000000e20" into "1e20".
fn trim_scientific_zeroes(text: String) -> String {
    let Some((mantissa, exponent)) = text.split_once('e') else {
        return text;
    };
    let trimmed_mantissa = trim_extra_zeroes(mantissa.to_string());
    format!("{}e{}", trimmed_mantissa, exponent)
}

// Tries scientific notation like "1.234568e20" with the most precision that
// still fits in 15 characters.
fn shrink_scientific_number(value: f64) -> String {
    // Try from the most precise mantissa down to the shortest one.
    for precision in (0..MAX_DISPLAY_LENGTH).rev() {
        let scientific_text = format!("{:.*e}", precision, value);
        let trimmed = trim_scientific_zeroes(scientific_text);
        if trimmed.len() <= MAX_DISPLAY_LENGTH {
            return trimmed;
        }
    }

    // Precision zero always fits for a finite number, but keep a safe last try.
    format!("{:.0e}", value)
}

// Returns the text the big display should show right now: the error message
// when something went wrong, or the current number otherwise.
pub fn visible_display_text(state: &CalculatorState) -> String {
    match &state.error_message {
        Some(message) => message.clone(),
        None => state.current_display.clone(),
    }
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

    // Don't let a decimal point push the number past the display limit.
    if state.current_display.len() >= MAX_DISPLAY_LENGTH {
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
fn calculate_two_numbers(first: f64, second: f64, operator: Operator) -> Result<f64, CalcError> {
    // Division is the only operation with a "bad input" case.
    if operator == Operator::Divide && second == 0.0 {
        return Err(CalcError::DivisionByZero);
    }

    // Pick the right math based on the operator.
    let answer = match operator {
        Operator::Add => first + second,
        Operator::Subtract => first - second,
        Operator::Multiply => first * second,
        Operator::Divide => first / second,
    };

    // If the answer got too big to represent, report that instead of
    // handing back an infinite number.
    if !answer.is_finite() {
        return Err(CalcError::NumberTooLong);
    }

    Ok(answer)
}

// Builds the small preview line like "16 × " that shows the work so far.
fn format_preview_for_operator(first_value: f64, operator: Operator) -> String {
    let first_text = format_number_for_screen(first_value);
    format!("{} {} ", first_text, operator.symbol())
}

// Builds the finished equation text like "12 + 8".
fn format_equation(first_value: f64, second_value: f64, operator: Operator) -> String {
    let first_text = format_number_for_screen(first_value);
    let second_text = format_number_for_screen(second_value);
    format!("{} {} {}", first_text, operator.symbol(), second_text)
}

// Stores a problem's friendly message so the display can show it.
fn set_error_message(state: &mut CalculatorState, problem: CalcError) {
    state.error_message = Some(problem.to_user_message());
}

// Clears the pending calculation after a failed operator press.
fn clear_pending_after_error(state: &mut CalculatorState, problem: CalcError) {
    set_error_message(state, problem);
    state.first_number = None;
    state.selected_operator = None;
    state.expression_preview = String::new();
}

// Finishes the waiting calculation (if any) using the number on screen.
// Hands back the value that becomes the next first number.
fn finish_pending_operation(
    state: &mut CalculatorState,
    screen_number: f64,
) -> Result<f64, CalcError> {
    let first_number = state.first_number.unwrap_or(0.0);
    let operator = state.selected_operator.unwrap_or(Operator::Add);

    // Run the math. Dividing by zero is the only failure case.
    let answer = calculate_two_numbers(first_number, screen_number, operator)?;

    // Show the answer on screen and hand it back as the new first number.
    state.current_display = format_number_for_screen(answer);
    Ok(answer)
}

// Handles a math operator key (+, -, *, /). Three situations to cover:
// two operators in a row (just swap), chaining (finish the pending math),
// or a plain new calculation.
fn handle_operator_press(state: &mut CalculatorState, next_operator: Operator) {
    // While an error is showing, ignore operator presses until the user types.
    if state.error_message.is_some() {
        return;
    }

    // Situation 1: two operators in a row (like + then ×). Just swap them.
    if state.start_fresh_number && state.selected_operator.is_some() {
        let first_number = state.first_number.unwrap_or(0.0);
        state.selected_operator = Some(next_operator);
        state.expression_preview = format_preview_for_operator(first_number, next_operator);
        return;
    }

    // Read the number currently on screen (a bad parse falls back to 0).
    let screen_number = state.current_display.parse::<f64>().unwrap_or(0.0);

    // Situation 2: finish pending math so chaining works left to right.
    let first_value = match finish_pending_operation(state, screen_number) {
        Ok(answer) => answer,
        Err(problem) => {
            clear_pending_after_error(state, problem);
            return;
        }
    };

    // Save everything for the next key press and show the work so far.
    state.first_number = Some(first_value);
    state.selected_operator = Some(next_operator);
    state.start_fresh_number = true;
    state.expression_preview = format_preview_for_operator(first_value, next_operator);
}

// Saves a finished calculation into history, shows it on the preview line,
// puts the answer on the display, and clears the pending operation.
fn finish_equals_calculation(state: &mut CalculatorState, expression: String, answer: f64) {
    state.expression_preview = format!("{} =", expression);

    let answer_text = format_number_for_screen(answer);
    state.current_display = answer_text.clone();
    repository::add_history_entry(state, expression, answer_text);

    state.first_number = None;
    state.selected_operator = None;
    state.start_fresh_number = true;
}

// Handles '=' or Enter. Finishes any pending operation, shows the answer,
// remembers the equation in history, or shows an error message.
fn handle_equals_press(state: &mut CalculatorState) {
    // While an error is showing, '=' does nothing until the user types again.
    if state.error_message.is_some() {
        return;
    }

    // Without a waiting operator or first number there is nothing to finish.
    let operator = match state.selected_operator {
        Some(selected) => selected,
        None => return,
    };
    let first_number = match state.first_number {
        Some(number) => number,
        None => return,
    };

    // Read the second number from the screen (bad text falls back to 0).
    let second_number = state.current_display.parse::<f64>().unwrap_or(0.0);
    let expression = format_equation(first_number, second_number, operator);

    // Run the math. If it fails, show the error and keep everything else.
    let answer = match calculate_two_numbers(first_number, second_number, operator) {
        Ok(value) => value,
        Err(problem) => {
            set_error_message(state, problem);
            return;
        }
    };

    // Show the answer, remember the equation, and reset for the next number.
    finish_equals_calculation(state, expression, answer);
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

    // Once the user edits a result with Backspace, the next digit should
    // append to what is left instead of replacing it.
    state.start_fresh_number = false;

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

    // Adding a minus sign would grow the text, so stop at the display limit.
    if state.current_display.len() >= MAX_DISPLAY_LENGTH {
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
        press(
            &mut state,
            vec![
                CalcInput::Digit('9'),
                CalcInput::Op(Operator::Subtract),
                CalcInput::Digit('4'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "5");

        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('6'),
                CalcInput::Op(Operator::Multiply),
                CalcInput::Digit('7'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "42");

        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('8'),
                CalcInput::Op(Operator::Divide),
                CalcInput::Digit('2'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "4");
    }

    // Chained input evaluates left to right: 5 + 3 × 2 = 16.
    #[test]
    fn chained_operations_evaluate_in_order() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('5'),
                CalcInput::Op(Operator::Add),
                CalcInput::Digit('3'),
                CalcInput::Op(Operator::Multiply),
                CalcInput::Digit('2'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "16");
    }

    // Pressing two operators in a row just swaps the operator: 9 + × 2 = 18.
    #[test]
    fn consecutive_operators_replace() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('9'),
                CalcInput::Op(Operator::Add),
                CalcInput::Op(Operator::Multiply),
                CalcInput::Digit('2'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "18");
    }

    // A second decimal point is blocked: typing 1 . 2 . 3 gives "1.23".
    #[test]
    fn decimal_point_is_protected() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('1'),
                CalcInput::Decimal,
                CalcInput::Digit('2'),
                CalcInput::Decimal,
                CalcInput::Digit('3'),
            ],
        );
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
        press(
            &mut state,
            vec![
                CalcInput::Digit('8'),
                CalcInput::Op(Operator::Divide),
                CalcInput::Digit('0'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(
            state.error_message,
            Some("Cannot divide by zero".to_string())
        );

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
        press(
            &mut state,
            vec![
                CalcInput::Digit('4'),
                CalcInput::Digit('5'),
                CalcInput::Op(Operator::Add),
                CalcInput::Digit('2'),
                CalcInput::ClearEntry,
            ],
        );
        assert_eq!(state.current_display, "0");
        assert_eq!(state.first_number, Some(45.0));
        assert_eq!(state.selected_operator, Some(Operator::Add));
    }

    // 'C' wipes everything but keeps the history list intact.
    #[test]
    fn clear_all_keeps_history() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('1'),
                CalcInput::Op(Operator::Add),
                CalcInput::Digit('1'),
                CalcInput::Equals,
                CalcInput::ClearAll,
            ],
        );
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

    // A decimal press is ignored once the display already has 15 characters.
    #[test]
    fn decimal_press_is_blocked_at_display_limit() {
        let mut state = CalculatorState::default();
        type_number(&mut state, "123456789012345");
        assert_eq!(state.current_display.len(), 15);

        handle_input(&mut state, CalcInput::Decimal);
        assert_eq!(state.current_display, "123456789012345");
        assert_eq!(state.current_display.len(), 15);
    }

    // Toggle sign cannot add a minus when the display is already full, but
    // taking a minus away is always allowed.
    #[test]
    fn toggle_sign_respects_display_limit() {
        // A 15-character positive number stays unchanged.
        let mut state = CalculatorState::default();
        type_number(&mut state, "123456789012345");
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "123456789012345");

        // A 14-character number has room for one more minus sign.
        let mut state = CalculatorState::default();
        type_number(&mut state, "12345678901234");
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "-12345678901234");
        assert_eq!(state.current_display.len(), 15);

        // Removing that minus is still allowed even at 15 characters.
        handle_input(&mut state, CalcInput::ToggleSign);
        assert_eq!(state.current_display, "12345678901234");
    }

    // Long results are shortened to fit the 15-character display limit.
    #[test]
    fn long_results_are_shortened_to_fit() {
        // 0.1 + 0.2 normally prints as 0.30000000000000004.
        let sum = 0.1 + 0.2;
        assert_eq!(format_number_for_screen(sum), "0.3");

        // One third keeps as many digits as fit.
        let one_third = format_number_for_screen(1.0 / 3.0);
        assert!(one_third.len() <= 15);
        assert!(!one_third.is_empty());

        // Very large and very tiny numbers both fit without going empty.
        let large_text = format_number_for_screen(1e20);
        assert!(large_text.len() <= 15);
        assert!(!large_text.is_empty());

        let tiny_text = format_number_for_screen(1e-12);
        assert!(tiny_text.len() <= 15);
        assert!(!tiny_text.is_empty());

        // Infinite values show an error, and negative zero becomes "0".
        assert_eq!(format_number_for_screen(f64::INFINITY), "Error");
        assert_eq!(format_number_for_screen(-0.0), "0");
    }

    // '=' without a pending operator does nothing at all.
    #[test]
    fn equals_without_pending_operator_does_nothing() {
        let mut state = CalculatorState::default();
        handle_input(&mut state, CalcInput::Equals);
        assert_eq!(state.current_display, "0");
        assert!(state.history.is_empty());
        assert_eq!(state.expression_preview, "");
    }

    // While an error is showing, operator, sign flip, and percent do nothing;
    // backspace clears the error and returns the display to "0".
    #[test]
    fn error_blocks_edits_until_backspace_clears_it() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('8'),
                CalcInput::Op(Operator::Divide),
                CalcInput::Digit('0'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(
            state.error_message,
            Some("Cannot divide by zero".to_string())
        );

        // These three inputs must leave the error state untouched.
        handle_input(&mut state, CalcInput::Op(Operator::Add));
        handle_input(&mut state, CalcInput::ToggleSign);
        handle_input(&mut state, CalcInput::Percent);
        assert_eq!(
            state.error_message,
            Some("Cannot divide by zero".to_string())
        );
        assert_eq!(state.current_display, "0");

        // Backspace clears the error and resets the screen to "0".
        handle_input(&mut state, CalcInput::Backspace);
        assert_eq!(state.error_message, None);
        assert_eq!(state.current_display, "0");
    }

    // The visible display text prefers the error message when one is set.
    #[test]
    fn visible_display_text_prefers_error_message() {
        let mut state = CalculatorState::default();
        assert_eq!(visible_display_text(&state), "0");

        state.current_display = "42".to_string();
        assert_eq!(visible_display_text(&state), "42");

        state.error_message = Some("Cannot divide by zero".to_string());
        assert_eq!(visible_display_text(&state), "Cannot divide by zero");
    }

    // Tiny and huge numbers keep their exact scientific-notation text.
    #[test]
    fn tiny_and_huge_numbers_use_scientific_notation() {
        assert_eq!(format_number_for_screen(1e-14), "1e-14");
        assert_eq!(format_number_for_screen(-1e-14), "-1e-14");
        assert_eq!(format_number_for_screen(1e20), "1e20");
        assert_eq!(format_number_for_screen(1.23456789e-12), "1.23456789e-12");
    }

    // Even the most extreme numbers always fit on the 15-character screen.
    #[test]
    fn extreme_values_always_fit_on_screen() {
        let extreme_values = [
            0.1 + 0.2,
            1.0 / 3.0,
            1e20,
            -1e20,
            1e-14,
            1.23456789e-12,
            f64::MAX,
            f64::MIN_POSITIVE,
            5e-324,
        ];
        for value in extreme_values {
            let text = format_number_for_screen(value);
            assert!(!text.is_empty());
            assert!(text.len() <= 15);
        }
    }

    // Editing a result with Backspace keeps editing instead of replacing.
    #[test]
    fn backspace_after_equals_starts_editing_the_result() {
        let mut state = CalculatorState::default();
        press(
            &mut state,
            vec![
                CalcInput::Digit('5'),
                CalcInput::Op(Operator::Add),
                CalcInput::Digit('5'),
                CalcInput::Equals,
            ],
        );
        assert_eq!(state.current_display, "10");

        handle_input(&mut state, CalcInput::Backspace);
        assert_eq!(state.current_display, "1");

        // Typing a digit now should append to the edited result.
        handle_input(&mut state, CalcInput::Digit('2'));
        assert_eq!(state.current_display, "12");
    }

    // Results that overflow become NumberTooLong instead of infinity.
    #[test]
    fn overflow_results_report_number_too_long() {
        let overflow = calculate_two_numbers(f64::MAX, 10.0, Operator::Multiply);
        assert_eq!(overflow, Err(CalcError::NumberTooLong));

        let mut state = CalculatorState {
            first_number: Some(f64::MAX),
            selected_operator: Some(Operator::Multiply),
            current_display: "10".to_string(),
            ..Default::default()
        };
        handle_input(&mut state, CalcInput::Equals);
        assert_eq!(
            state.error_message,
            Some("That number is too long".to_string())
        );
        assert!(state.history.is_empty());
    }
}
