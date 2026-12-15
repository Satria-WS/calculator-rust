// WHAT THIS FILE DOES: Defines the calculator's keyboard actions and teaches GPUI
// which physical key triggers which one. Each action is a tiny label that GPUI
// dispatches when its key is pressed; the calculator view listens for these
// labels so typing numbers on the keyboard works without touching the mouse.

use gpui::{App, KeyBinding};

// Every keyboard action the calculator understands. Each name here becomes its
// own tiny type. When GPUI's key matcher fires one of these, the calculator
// view (in features/calculator/view.rs) turns it into the matching CalcInput.
gpui::actions!(
    calculator,
    [
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Decimal,
        Add,
        Subtract,
        Multiply,
        Divide,
        Equals,
        Backspace,
        ClearAll,
        ToggleSign,
        Percent,
        CopyResult
    ]
);

// Teaches GPUI the key-to-action map. We hand GPUI the whole list of bindings
// at once, before the window opens, so keys work the moment the app launches.
pub fn register_keybindings(cx: &mut App) {
    // Build the full list of bindings, one per key.
    let bindings = vec![
        // The ten number keys.
        KeyBinding::new("0", Digit0, None),
        KeyBinding::new("1", Digit1, None),
        KeyBinding::new("2", Digit2, None),
        KeyBinding::new("3", Digit3, None),
        KeyBinding::new("4", Digit4, None),
        KeyBinding::new("5", Digit5, None),
        KeyBinding::new("6", Digit6, None),
        KeyBinding::new("7", Digit7, None),
        KeyBinding::new("8", Digit8, None),
        KeyBinding::new("9", Digit9, None),
        // The decimal point.
        KeyBinding::new(".", Decimal, None),
        // The four math operators. '*' and '/' are the keyboard keys; the
        // calculator shows the pretty × and ÷ symbols instead.
        KeyBinding::new("+", Add, None),
        KeyBinding::new("-", Subtract, None),
        KeyBinding::new("*", Multiply, None),
        KeyBinding::new("/", Divide, None),
        // Both '=' and Enter mean "finish the calculation".
        KeyBinding::new("enter", Equals, None),
        KeyBinding::new("=", Equals, None),
        // Editing keys.
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("escape", ClearAll, None),
        KeyBinding::new("%", Percent, None),
        // Copy the current number to the clipboard (Ctrl+C or Cmd+C).
        KeyBinding::new("ctrl-c", CopyResult, None),
        KeyBinding::new("cmd-c", CopyResult, None),
    ];

    // Hand the whole list to GPUI in one call.
    cx.bind_keys(bindings);
}