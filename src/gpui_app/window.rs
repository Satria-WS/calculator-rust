// WHAT THIS FILE DOES: Opens the calculator's native window at a fixed size
// and mounts the CalculatorView inside it. Everything else about the
// calculator lives in the features/calculator folder — this file only
// creates the window shell.

use gpui::{App, AppContext, Bounds, TaskExt, WindowBounds, WindowOptions, px, size};

use crate::common::theme::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::features::calculator::view::CalculatorView;

// Opens the calculator window at 340 x 540 pixels, centered on the screen,
// with the real CalculatorView mounted as its root view.
pub fn open_calculator_window(cx: &mut App) {
    // Build the exact window size from our theme constants.
    let window_size = size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT));

    // Ask GPUI where to put the window — centered, at the size we chose.
    let window_bounds = Bounds::centered(None, window_size, cx);

    // Open the window and mount the CalculatorView inside it. Once the view
    // exists, hand it the keyboard focus right away — that is the fifth and
    // last link of the keyboard chain, so typing works at launch without
    // clicking anything first.
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(window_bounds)),
            // Keep the calculator at its original 340 x 540 size: no resizing
            // border and no maximize button, so the layout never stretches.
            is_resizable: false,
            ..Default::default()
        },
        |window, cx| {
            // Create the calculator view inside the new window.
            let view = cx.new(CalculatorView::new);

            // Grab the view's focus handle and focus it immediately.
            let focus_handle = view.read(cx).grab_focus_handle();
            window.focus(&focus_handle, cx);
            view
        },
    )
    .detach_and_log_err(cx);
}
