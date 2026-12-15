// WHAT THIS FILE DOES: Draws the calculator's keypad — one button helper plus
// the 4 columns × 5 rows grid of buttons. Every button click sends a CalcInput
// to the pure-Rust math engine through the view's press_button method. It
// lives in its own file because view.rs grew past 250 lines.

use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, rgb,
};

use crate::common::theme::{
    COLOR_ACTION_BTN, COLOR_NUMBER_BTN, COLOR_OPERATOR_BTN, COLOR_TEXT_PRIMARY,
};
use crate::features::calculator::model::{CalcInput, Operator};

use super::view::CalculatorView;

// The keypad layout, row by row from top to bottom. Each button is a tuple of
// its label, background color, and the input it sends to the math engine.
const KEYPAD_ROWS: [[(&str, u32, CalcInput); 4]; 5] = [
    [
        ("C", COLOR_ACTION_BTN, CalcInput::ClearAll),
        ("CE", COLOR_ACTION_BTN, CalcInput::ClearEntry),
        ("%", COLOR_ACTION_BTN, CalcInput::Percent),
        (
            "\u{00F7}",
            COLOR_OPERATOR_BTN,
            CalcInput::Op(Operator::Divide),
        ),
    ],
    [
        ("7", COLOR_NUMBER_BTN, CalcInput::Digit('7')),
        ("8", COLOR_NUMBER_BTN, CalcInput::Digit('8')),
        ("9", COLOR_NUMBER_BTN, CalcInput::Digit('9')),
        (
            "\u{00D7}",
            COLOR_OPERATOR_BTN,
            CalcInput::Op(Operator::Multiply),
        ),
    ],
    [
        ("4", COLOR_NUMBER_BTN, CalcInput::Digit('4')),
        ("5", COLOR_NUMBER_BTN, CalcInput::Digit('5')),
        ("6", COLOR_NUMBER_BTN, CalcInput::Digit('6')),
        (
            "\u{2212}",
            COLOR_OPERATOR_BTN,
            CalcInput::Op(Operator::Subtract),
        ),
    ],
    [
        ("1", COLOR_NUMBER_BTN, CalcInput::Digit('1')),
        ("2", COLOR_NUMBER_BTN, CalcInput::Digit('2')),
        ("3", COLOR_NUMBER_BTN, CalcInput::Digit('3')),
        ("+", COLOR_OPERATOR_BTN, CalcInput::Op(Operator::Add)),
    ],
    [
        ("+/-", COLOR_ACTION_BTN, CalcInput::ToggleSign),
        ("0", COLOR_NUMBER_BTN, CalcInput::Digit('0')),
        (".", COLOR_NUMBER_BTN, CalcInput::Decimal),
        ("=", COLOR_OPERATOR_BTN, CalcInput::Equals),
    ],
];

impl CalculatorView {
    // One keypad button. Takes its label, background color, and the input it
    // will send to the math engine when clicked. Hover and active feedback
    // make it feel responsive.
    fn render_button(
        &self,
        label: &'static str,
        bg_color: u32,
        input: CalcInput,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(SharedString::from(label))
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .rounded_md()
            .py_2()
            .bg(rgb(bg_color))
            .hover(|style| style.bg(rgb(0x4a4a4a)))
            .active(|style| style.bg(rgb(0x5a5a5a)))
            .cursor_pointer()
            .text_color(rgb(COLOR_TEXT_PRIMARY))
            // When clicked, send this button's input to our calculator and
            // tell GPUI to redraw the screen.
            .on_click(cx.listener(move |view, _event: &ClickEvent, _window, cx| {
                view.press_button(input, cx);
            }))
            .child(SharedString::from(label))
    }

    // Builds one row of the keypad from a list of button tuples
    // (label, background color, input). The row grows to share the leftover
    // window height so the buttons stay big and comfortable to click.
    fn render_keypad_row(
        &self,
        buttons: Vec<(&'static str, u32, CalcInput)>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut row = div().flex().gap_2().flex_1();
        for (label, bg_color, input) in buttons {
            row = row.child(self.render_button(label, bg_color, input, cx));
        }
        row
    }

    // The 4 columns × 5 rows keypad, built row by row with GPUI flexbox.
    pub(super) fn render_keypad(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // Stack the five rows into the full keypad column, filling whatever
        // height is left below the display and history drawer.
        let mut keypad = div().flex().flex_col().gap_2().flex_1();
        for row in KEYPAD_ROWS {
            keypad = keypad.child(self.render_keypad_row(row.to_vec(), cx));
        }
        keypad
    }
}
