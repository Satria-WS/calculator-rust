// WHAT THIS FILE DOES: Draws the calculator on screen and connects mouse clicks
// to the pure-Rust math engine. It owns the calculator's memory (state) and the
// focus handle so keyboard shortcuts can find this view later. It never does
// any math itself — every button just sends a CalcInput to service.rs.

use gpui::{
    App, ClickEvent, ClipboardItem, Context, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    Window, div, rgb,
};

use crate::common::theme::{COLOR_BACKGROUND, COLOR_TEXT_MUTED, COLOR_TEXT_PRIMARY};
use crate::features::calculator::model::{CalcInput, CalculatorState, Operator};
use crate::features::calculator::repository;
use crate::features::calculator::service;
use crate::gpui_app::actions::*;

// The calculator view: remembers the calculator's state, its focus handle
// (needed so keyboard keys can reach it), and whether the history drawer
// is currently open.
pub struct CalculatorView {
    // The calculator's memory. Marked pub(super) so the display.rs and
    // keypad.rs sibling files can read and update it.
    pub(super) state: CalculatorState,
    focus_handle: FocusHandle,
    show_history: bool,
}

impl CalculatorView {
    // Creates a fresh calculator with an empty memory and a focus handle
    // so GPUI knows which part of the screen owns the keyboard.
    pub fn new(cx: &mut Context<Self>) -> Self {
        CalculatorView {
            state: CalculatorState::default(),
            focus_handle: cx.focus_handle(),
            show_history: false,
        }
    }

    // Every button press and key press goes through here: hand the input to
    // the pure-Rust math engine, then tell GPUI to redraw. The keypad file
    // (keypad.rs) calls this when a button is clicked.
    pub(super) fn press_button(&mut self, input: CalcInput, cx: &mut Context<Self>) {
        service::handle_input(&mut self.state, input);
        cx.notify();
    }

    // Hands out a copy of the focus handle so the window code can focus
    // this view right when it opens (the last link of the keyboard chain).
    pub fn grab_focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    // The open drawer's list: one small muted line per finished calculation,
    // newest at the bottom. Reads straight from the repository's history list.
    fn render_history_lines(&self) -> impl IntoElement {
        // Start with an empty column of history lines.
        let mut history_panel = div().flex().flex_col().gap_1();

        // Walk the finished calculations and turn each one into a text line.
        for entry in repository::get_recent_history(&self.state) {
            let line = format!("{} = {}", entry.expression, entry.result);
            history_panel = history_panel.child(
                div()
                    .text_sm()
                    .text_color(rgb(COLOR_TEXT_MUTED))
                    .child(SharedString::from(line)),
            );
        }

        history_panel
    }

    // The button that wipes the history list. Clicking it calls the
    // repository's clear_history and redraws the screen.
    fn render_clear_history_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(SharedString::from("clear-history"))
            .text_sm()
            .text_color(rgb(COLOR_TEXT_MUTED))
            .cursor_pointer()
            .hover(|style| style.text_color(rgb(COLOR_TEXT_PRIMARY)))
            // When clicked, wipe the history list and redraw.
            .on_click(cx.listener(|view, _event: &ClickEvent, _window, cx| {
                repository::clear_history(&mut view.state);
                cx.notify();
            }))
            .child(SharedString::from("Clear History"))
    }
}

// Tells GPUI that this view can own the keyboard focus (link 2 of the
// 5-link keyboard chain — more links get wired up in Phase 5).
impl Focusable for CalculatorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

// GPUI calls render() whenever it needs to redraw the window: a small
// history toggle sits on top, the display panel below it, the history drawer
// (when open) under that, and the keypad grid always fills the rest.
// The root div also carries keyboard links 3 and 4: it tracks the view's
// focus handle and listens for every keyboard action defined in
// gpui_app/actions.rs. Each listener simply forwards the matching input to
// press_button, which hands it to the pure-Rust math engine.
impl Render for CalculatorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The small "History" button flips the drawer open or shut.
        let toggle_label: &'static str = if self.show_history {
            "Hide History"
        } else {
            "History"
        };
        let history_toggle = div()
            .id(SharedString::from("history-toggle"))
            .text_sm()
            .text_color(rgb(COLOR_TEXT_MUTED))
            .cursor_pointer()
            .hover(|style| style.text_color(rgb(COLOR_TEXT_PRIMARY)))
            // Flip the drawer flag and ask GPUI to redraw with the new flag.
            .on_click(cx.listener(|view, _event: &ClickEvent, _window, cx| {
                view.show_history = !view.show_history;
                cx.notify();
            }))
            .child(SharedString::from(toggle_label));

        // Start the window's content stack: background color, focus tracking
        // (keyboard link 3), all the keyboard action listeners (link 4),
        // then the toggle button and the display panel.
        let mut window_content = div()
            .bg(rgb(COLOR_BACKGROUND))
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .px_2()
            .track_focus(&self.focus_handle)
            // The ten number keys.
            .on_action(cx.listener(|view, _: &Digit0, _window, cx| view.press_button(CalcInput::Digit('0'), cx)))
            .on_action(cx.listener(|view, _: &Digit1, _window, cx| view.press_button(CalcInput::Digit('1'), cx)))
            .on_action(cx.listener(|view, _: &Digit2, _window, cx| view.press_button(CalcInput::Digit('2'), cx)))
            .on_action(cx.listener(|view, _: &Digit3, _window, cx| view.press_button(CalcInput::Digit('3'), cx)))
            .on_action(cx.listener(|view, _: &Digit4, _window, cx| view.press_button(CalcInput::Digit('4'), cx)))
            .on_action(cx.listener(|view, _: &Digit5, _window, cx| view.press_button(CalcInput::Digit('5'), cx)))
            .on_action(cx.listener(|view, _: &Digit6, _window, cx| view.press_button(CalcInput::Digit('6'), cx)))
            .on_action(cx.listener(|view, _: &Digit7, _window, cx| view.press_button(CalcInput::Digit('7'), cx)))
            .on_action(cx.listener(|view, _: &Digit8, _window, cx| view.press_button(CalcInput::Digit('8'), cx)))
            .on_action(cx.listener(|view, _: &Digit9, _window, cx| view.press_button(CalcInput::Digit('9'), cx)))
            // The decimal point, four operators, equals and enter.
            .on_action(cx.listener(|view, _: &Decimal, _window, cx| view.press_button(CalcInput::Decimal, cx)))
            .on_action(cx.listener(|view, _: &Add, _window, cx| view.press_button(CalcInput::Op(Operator::Add), cx)))
            .on_action(cx.listener(|view, _: &Subtract, _window, cx| view.press_button(CalcInput::Op(Operator::Subtract), cx)))
            .on_action(cx.listener(|view, _: &Multiply, _window, cx| view.press_button(CalcInput::Op(Operator::Multiply), cx)))
            .on_action(cx.listener(|view, _: &Divide, _window, cx| view.press_button(CalcInput::Op(Operator::Divide), cx)))
            .on_action(cx.listener(|view, _: &Equals, _window, cx| view.press_button(CalcInput::Equals, cx)))
            // Editing keys: backspace and escape (clear everything).
            .on_action(cx.listener(|view, _: &Backspace, _window, cx| view.press_button(CalcInput::Backspace, cx)))
            .on_action(cx.listener(|view, _: &ClearAll, _window, cx| view.press_button(CalcInput::ClearAll, cx)))
            // Percent, and Ctrl/Cmd+C which copies the number on screen.
            .on_action(cx.listener(|view, _: &Percent, _window, cx| view.press_button(CalcInput::Percent, cx)))
            .on_action(cx.listener(|view, _: &CopyResult, _window, cx| {
                // Copy the number on screen to the system clipboard.
                let text_to_copy = view.state.current_display.clone();
                cx.write_to_clipboard(ClipboardItem::new_string(text_to_copy));
            }))
            .child(history_toggle)
            .child(self.render_display());

        // When the drawer is open, list the finished calculations below the
        // display, plus a button that wipes them.
        if self.show_history {
            window_content = window_content.child(self.render_history_lines());
            window_content = window_content.child(self.render_clear_history_button(cx));
        }

        // The keypad always sits at the bottom.
        window_content = window_content.child(self.render_keypad(cx));
        window_content
    }
}