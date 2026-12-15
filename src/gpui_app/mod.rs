// WHAT THIS FILE DOES: Groups everything that wires up the GPUI window itself —
// opening the window and (later) registering keyboard actions. The calculator's
// own logic stays out of here.

pub mod actions;
pub mod window;

pub use actions::register_keybindings;
pub use window::open_calculator_window;