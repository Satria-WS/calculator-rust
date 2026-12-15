// WHAT THIS FILE DOES: Draws the calculator on screen and connects mouse clicks
// to the pure-Rust math engine. It owns the calculator's memory (state) and the
// focus handle so keyboard shortcuts can find this view.

use gpui::{
    App, ClickEvent, ClipboardItem, Context, Div, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    div, px, rgb,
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
    // the pure-Rust math engine, then tell GPUI to redraw.
    pub(super) fn press_button(&mut self, input: CalcInput, cx: &mut Context<Self>) {
        service::handle_input(&mut self.state, input);
        cx.notify();
    }

    // Hands out a copy of the focus handle so the window can focus this view
    // right when it opens (the last link of the keyboard chain).
    pub fn grab_focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    // The open drawer's list: one small muted line per finished calculation,
    // newest at the top so the latest results are visible right away without
    // having to scroll. Reads straight from the repository's history list.
    fn render_history_lines(&self) -> impl IntoElement {
        // Start with an empty scrollable column of history lines so a full
        // list of 20 entries never pushes the keypad out of the window.
        let mut history_panel = div()
            .id(SharedString::from("history-list"))
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .max_h(px(100.0))
            .overflow_y_scroll();

        // Walk the finished calculations newest first and turn each into a line.
        for entry in repository::get_recent_history(&self.state).iter().rev() {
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

    // The top "History"/"Hide History" button that flips the drawer open or shut.
    fn render_history_toggle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle_label: &'static str = if self.show_history {
            "Hide History"
        } else {
            "History"
        };
        div()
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
            .child(SharedString::from(toggle_label))
    }

    // The open drawer: the finished calculation lines plus the clear button.
    fn render_history_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.render_history_lines())
            .child(self.render_clear_history_button(cx))
    }

    // Attaches one keyboard action listener that forwards a fixed input to
    // press_button, so the full action list below stays short and readable.
    fn wire_single_action<ActionType: gpui::Action>(
        &self,
        root: Div,
        input: CalcInput,
        cx: &mut Context<Self>,
    ) -> Div {
        root.on_action(
            cx.listener(move |view, _: &ActionType, _window, cx| view.press_button(input, cx)),
        )
    }

    // Attaches every keyboard action listener to the root window div. Each
    // listener forwards the matching input to press_button, which hands it to
    // the pure-Rust math engine.
    fn wire_keyboard_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let mut root = root;
        // The ten number keys.
        root = self.wire_single_action::<Digit0>(root, CalcInput::Digit('0'), cx);
        root = self.wire_single_action::<Digit1>(root, CalcInput::Digit('1'), cx);
        root = self.wire_single_action::<Digit2>(root, CalcInput::Digit('2'), cx);
        root = self.wire_single_action::<Digit3>(root, CalcInput::Digit('3'), cx);
        root = self.wire_single_action::<Digit4>(root, CalcInput::Digit('4'), cx);
        root = self.wire_single_action::<Digit5>(root, CalcInput::Digit('5'), cx);
        root = self.wire_single_action::<Digit6>(root, CalcInput::Digit('6'), cx);
        root = self.wire_single_action::<Digit7>(root, CalcInput::Digit('7'), cx);
        root = self.wire_single_action::<Digit8>(root, CalcInput::Digit('8'), cx);
        root = self.wire_single_action::<Digit9>(root, CalcInput::Digit('9'), cx);
        // The decimal point, four operators, equals and enter.
        root = self.wire_single_action::<Decimal>(root, CalcInput::Decimal, cx);
        root = self.wire_single_action::<Add>(root, CalcInput::Op(Operator::Add), cx);
        root = self.wire_single_action::<Subtract>(root, CalcInput::Op(Operator::Subtract), cx);
        root = self.wire_single_action::<Multiply>(root, CalcInput::Op(Operator::Multiply), cx);
        root = self.wire_single_action::<Divide>(root, CalcInput::Op(Operator::Divide), cx);
        root = self.wire_single_action::<Equals>(root, CalcInput::Equals, cx);
        // Editing keys: backspace, delete (clear entry), escape (clear all),
        // and F9 for flipping the sign.
        root = self.wire_single_action::<Backspace>(root, CalcInput::Backspace, cx);
        root = self.wire_single_action::<ClearEntry>(root, CalcInput::ClearEntry, cx);
        root = self.wire_single_action::<ClearAll>(root, CalcInput::ClearAll, cx);
        root = self.wire_single_action::<ToggleSign>(root, CalcInput::ToggleSign, cx);
        // Percent, and Ctrl/Cmd+C which copies what the display shows.
        root = self.wire_single_action::<Percent>(root, CalcInput::Percent, cx);
        root.on_action(cx.listener(|view, _: &CopyResult, _window, cx| {
            // Copy the visible display text (including any error) to the clipboard.
            let text_to_copy = service::visible_display_text(&view.state);
            cx.write_to_clipboard(ClipboardItem::new_string(text_to_copy));
        }))
    }
}

// Tells GPUI that this view can own the keyboard focus (keyboard link 2).
impl Focusable for CalculatorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

// GPUI calls render() whenever it needs to redraw the window: history toggle,
// display panel, history drawer (when open), and the keypad grid. The root div
// also carries keyboard links 3 and 4 (focus tracking + action listeners).
impl Render for CalculatorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Start the window's content stack with background and focus tracking.
        let root = div()
            .bg(rgb(COLOR_BACKGROUND))
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .px_2()
            .track_focus(&self.focus_handle);
        // Wire all the keyboard action listeners (keyboard link 4) onto the root.
        let mut window_content = self.wire_keyboard_actions(root, cx);
        // The small history toggle sits above the display panel.
        window_content = window_content.child(self.render_history_toggle(cx));
        window_content = window_content.child(self.render_display());
        // When the drawer is open, show the history list and clear button.
        if self.show_history {
            window_content = window_content.child(self.render_history_drawer(cx));
        }
        // The keypad always sits at the bottom.
        window_content = window_content.child(self.render_keypad(cx));
        window_content
    }
}
