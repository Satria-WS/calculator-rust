// WHAT THIS FILE DOES: Holds the calculator's look-and-feel in one place — the window
// size and every color used on screen. If we ever want a new color scheme, we only
// have to change the numbers here, never inside the UI code.

// How big the calculator window is, in pixels. 340 wide and 540 tall keeps the
// keypad comfortable without letting the window grow too large.
pub const WINDOW_WIDTH: f32 = 340.0;
pub const WINDOW_HEIGHT: f32 = 540.0;

// The dark background color behind the whole app.
pub const COLOR_BACKGROUND: u32 = 0x1a1a1a;

// The slightly lighter box that holds the display numbers at the top.
pub const COLOR_DISPLAY_BG: u32 = 0x242424;

// Number keys (0-9 and the dot) get this gray button color.
pub const COLOR_NUMBER_BTN: u32 = 0x2e2e2e;

// Operator keys (÷, ×, −, +, =) get this warm accent color so they stand out.
pub const COLOR_OPERATOR_BTN: u32 = 0x3d5afe;

// Extra keys (C, CE, %, +/-) get this softer gray-blue so they are noticeable
// but not as loud as the math operators.
pub const COLOR_ACTION_BTN: u32 = 0x3a3a3a;

// The main text color — bright white numbers on the dark display.
pub const COLOR_TEXT_PRIMARY: u32 = 0xf5f5f5;

// The muted gray used for small helper text like the expression preview.
pub const COLOR_TEXT_MUTED: u32 = 0x9e9e9e;

// Red, reserved for showing error messages like "Cannot divide by zero".
pub const COLOR_ERROR: u32 = 0xef5350;
