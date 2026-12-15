# calculator-rust

A native GPUI desktop calculator built in pure Rust. The window is 340 × 540 pixels and
the math engine is 100% pure Rust with zero GPUI imports, so the core can be tested
without opening a window. The only dependencies are `gpui` and `gpui_platform`
(pinned to `=0.3.0`).

## Features

- Standard arithmetic: addition, subtraction, multiplication, and division
- Fixed 340 × 540 window, centered on launch and locked against resizing or maximizing
- Left-to-right chained calculations (for example `5 + 3 × 2 = 16`)
- Mouse clicks and full keyboard input
- Clipboard copy of the visible display text (Ctrl+C or Cmd+C)
- In-memory history drawer capped at 20 entries, newest first; history resets when the app closes
- Display values kept to 15 characters, with rounded fixed and scientific fallbacks
- Clear error handling for division by zero

## Commands

```bash
cargo check                 # verify the project compiles
cargo run                   # launch the native window (requires a display)
cargo test                  # run all 27 unit tests (no GUI needed)
cargo test basic_addition   # run a single test by name filter
cargo clippy --all-targets  # lint (zero warnings expected)
cargo fmt --check           # verify formatting
```

`cargo run` opens a real GPU window and needs a display; it will not run headless.

Toolchain observed in this workspace: rustc/cargo 1.100.0, edition 2024.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `0`-`9` | Type a digit |
| `.` | Decimal point |
| `+`, `-`, `*`, `/` | Add, subtract, multiply, divide |
| `Enter` or `=` | Finish the calculation |
| `Backspace` | Delete the last character |
| `Delete` | Clear the current entry (`CE`) |
| `Escape` | Clear everything (`C`) |
| `F9` | Toggle the sign (`+/-`) |
| `%` | Divide the current number by 100 |
| `Ctrl+C` or `Cmd+C` | Copy the visible display text |

## Project Layout

| Path | What it does |
| --- | --- |
| `src/main.rs` | Entry point: registers keybindings and opens the window |
| `src/gpui_app/` | Window setup and keyboard actions/keybindings |
| `src/common/` | Window size, color theme, and `CalcError` messages |
| `src/features/calculator/model.rs` | `Operator`, `CalcInput`, `HistoryEntry`, `CalculatorState` |
| `src/features/calculator/repository.rs` | In-memory history storage capped at 20 entries |
| `src/features/calculator/service.rs` | Pure-Rust math rules, input handling, number formatting |
| `src/features/calculator/view.rs` | Root view, focus chain, history drawer, clipboard copy |
| `src/features/calculator/display.rs` | Display panel rendering |
| `src/features/calculator/keypad.rs` | 4-column × 5-row keypad grid rendering |
| `plan/` | Architecture plan and step-by-step roadmap |

## Tests

`cargo test` runs 27 unit tests: 23 in `service.rs`, 3 in `repository.rs`, and 1 in
`error.rs`. All tests are pure Rust and need no display.
