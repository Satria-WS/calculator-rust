// WHAT THIS FILE DOES: Draws the calculator's top display panel — the small
// muted preview line (like "12 + 8 =") above the big right-aligned number.
// When an error is showing, the error text appears in red instead. It lives
// in its own file because view.rs grew past 250 lines.

use gpui::{IntoElement, ParentElement, SharedString, Styled, div, rgb};

use crate::common::theme::{COLOR_DISPLAY_BG, COLOR_ERROR, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY};

use super::service;
use super::view::CalculatorView;

impl CalculatorView {
    // The top panel: a small muted preview line above a big right-aligned
    // number. If an error is showing, the error text appears in red instead.
    pub(super) fn render_display(&self) -> impl IntoElement {
        // Turn just the two text fields into lightweight shared strings —
        // never clone the whole state. The service decides whether the big
        // line shows the current number or the error message.
        let preview_text = SharedString::from(self.state.expression_preview.clone());
        let display_text = SharedString::from(service::visible_display_text(&self.state));

        div()
            .flex()
            .flex_col()
            .bg(rgb(COLOR_DISPLAY_BG))
            .rounded_md()
            .px_4()
            .py_4()
            .gap_2()
            // Small muted preview line, e.g. "12 + 8 ="
            .child(
                div()
                    .w_full()
                    .text_sm()
                    .text_color(rgb(COLOR_TEXT_MUTED))
                    .child(preview_text),
            )
            // The big number (or error message) below it, right-aligned.
            .child(
                div()
                    .w_full()
                    .text_right()
                    .text_3xl()
                    .text_color(if self.state.error_message.is_some() {
                        rgb(COLOR_ERROR)
                    } else {
                        rgb(COLOR_TEXT_PRIMARY)
                    })
                    .child(display_text),
            )
    }
}
