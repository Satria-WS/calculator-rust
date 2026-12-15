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

    // The 4 columns × 5 rows keypad, built row by row with GPUI flexbox.
    pub(super) fn render_keypad(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // Row 1: clear, clear entry, percent, divide.
        let row_one = div()
            .flex()
            .gap_2()
            .child(self.render_button("C", COLOR_ACTION_BTN, CalcInput::ClearAll, cx))
            .child(self.render_button("CE", COLOR_ACTION_BTN, CalcInput::ClearEntry, cx))
            .child(self.render_button("%", COLOR_ACTION_BTN, CalcInput::Percent, cx))
            .child(self.render_button("\u{00F7}", COLOR_OPERATOR_BTN, CalcInput::Op(Operator::Divide), cx));

        // Row 2: 7, 8, 9, multiply.
        let row_two = div()
            .flex()
            .gap_2()
            .child(self.render_button("7", COLOR_NUMBER_BTN, CalcInput::Digit('7'), cx))
            .child(self.render_button("8", COLOR_NUMBER_BTN, CalcInput::Digit('8'), cx))
            .child(self.render_button("9", COLOR_NUMBER_BTN, CalcInput::Digit('9'), cx))
            .child(self.render_button("\u{00D7}", COLOR_OPERATOR_BTN, CalcInput::Op(Operator::Multiply), cx));

        // Row 3: 4, 5, 6, minus.
        let row_three = div()
            .flex()
            .gap_2()
            .child(self.render_button("4", COLOR_NUMBER_BTN, CalcInput::Digit('4'), cx))
            .child(self.render_button("5", COLOR_NUMBER_BTN, CalcInput::Digit('5'), cx))
            .child(self.render_button("6", COLOR_NUMBER_BTN, CalcInput::Digit('6'), cx))
            .child(self.render_button("\u{2212}", COLOR_OPERATOR_BTN, CalcInput::Op(Operator::Subtract), cx));

        // Row 4: 1, 2, 3, plus.
        let row_four = div()
            .flex()
            .gap_2()
            .child(self.render_button("1", COLOR_NUMBER_BTN, CalcInput::Digit('1'), cx))
            .child(self.render_button("2", COLOR_NUMBER_BTN, CalcInput::Digit('2'), cx))
            .child(self.render_button("3", COLOR_NUMBER_BTN, CalcInput::Digit('3'), cx))
            .child(self.render_button("+", COLOR_OPERATOR_BTN, CalcInput::Op(Operator::Add), cx));

        // Row 5: sign flip, 0, decimal point, equals.
        let row_five = div()
            .flex()
            .gap_2()
            .child(self.render_button("+/-", COLOR_ACTION_BTN, CalcInput::ToggleSign, cx))
            .child(self.render_button("0", COLOR_NUMBER_BTN, CalcInput::Digit('0'), cx))
            .child(self.render_button(".", COLOR_NUMBER_BTN, CalcInput::Decimal, cx))
            .child(self.render_button("=", COLOR_OPERATOR_BTN, CalcInput::Equals, cx));

        // Stack the five rows into the full keypad column.
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(row_one)
            .child(row_two)
            .child(row_three)
            .child(row_four)
            .child(row_five)
    }
}