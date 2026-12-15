// WHAT THIS FILE DOES: Starts the whole calculator app. It creates the GPUI
// application, registers anything the app needs (like keyboard shortcuts, later),
// and opens the calculator window. That is all it does — every other job lives
// in the modules below.

mod common;
mod features;
mod gpui_app;

use gpui::App;
use gpui_platform::application;

fn main() {
    // Boot the GPUI application. Everything happens inside this closure.
    application().run(|cx: &mut App| {
        // Teach GPUI which keyboard key triggers which calculator action,
        // so typing works as soon as the window opens.
        gpui_app::register_keybindings(cx);

        // Open the calculator window with the real calculator view inside.
        gpui_app::open_calculator_window(cx);

        // Make our app the active window so it appears in front on launch.
        cx.activate(true);
    });
}