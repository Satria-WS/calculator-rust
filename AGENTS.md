# AGENTS.md — calculator-rust

## Project Overview

A GPUI desktop calculator (340×540 px window) built in pure Rust, with mouse and keyboard
input, a history drawer, and clipboard copy. The architecture (see `plan/`) is a 4-layer
layout: `main.rs` entry point, `gpui_app/` (window + keyboard wiring), `common/`
(theme + error types), and `features/calculator/` (model, repository, service, view).
The math engine must be 100% pure Rust with zero GPUI imports so it is testable without a GUI.

**Current state:** the roadmap is fully executed and every checkbox in
`plan/calculator-rust.txt` section 7 is marked `[x]`. The build is clean:
`cargo fmt --check`, `cargo check`, and `cargo clippy --all-targets` produce zero
warnings, and `cargo test` passes 27 tests (23 in service.rs, 3 in repository.rs,
1 in error.rs). Keyboard input is wired through the full 5-link GPUI chain (actions
+ keybindings in `gpui_app/actions.rs`, `track_focus` + `on_action` on the root div
in `view.rs`, `window.focus` at launch in `window.rs`). All 22 declared actions have
both a keybinding and an `.on_action` listener: `Delete` is `ClearEntry` and `F9`
toggles the sign. `view.rs` was split into `display.rs`/`keypad.rs` per the 250-line
rule and the history drawer scrolls so 20 entries cannot overflow the window.
`README.md`, `LICENSE` (MIT), and a GitHub Actions CI workflow
(`.github/workflows/ci.yml`) exist. `CalcError::NumberTooLong` is raised when a
calculation overflows; only `CalcError::InvalidNumber` remains a reserved label
marked `#[allow(dead_code)]`.

## Commands

```bash
cargo check                 # verify the project compiles (run after every task)
cargo fmt --check           # verify formatting (must stay clean)
cargo run                   # launch the native window (needs a display; GPUI)
cargo test                  # run the 27 unit tests (all pure Rust, no GUI needed)
cargo test test_name        # run a single test by name filter, e.g. `cargo test basic_addition`
cargo clippy --all-targets  # lint (must stay at zero warnings)
```

Toolchain in use: rustc/cargo 1.100.0, edition 2024 (set in `Cargo.toml`; the plan
documents have been aligned to match).

## Code Layout

`src/` is 1718 lines total; `service.rs` (911 lines) is the biggest file.
All functions now fit within the ~35-line guideline (the 22 keyboard listeners
use the small `wire_single_action` helper).

```
Cargo.toml                              # package name "calculator-rust", edition 2024; deps pinned: gpui = "=0.3.0", gpui_platform = "=0.3.0" (font-kit, wayland, x11)
Cargo.lock                              # already resolved (gpui 0.3.0 present)
.gitignore                              # ignores /target only
.gitattributes                          # normalizes text files to LF line endings
README.md                               # overview, features, commands, keyboard shortcuts, layout, test count
LICENSE                                 # MIT license (Copyright (c) 2026 calculator-rust contributors)
.github/workflows/ci.yml                # GitHub Actions CI on windows-latest: fmt, clippy, test (no GUI launch)
src/main.rs                             # boots the app: register_keybindings, open_calculator_window, cx.activate(true)
src/gpui_app/mod.rs                     # re-exports open_calculator_window + register_keybindings
src/gpui_app/actions.rs                 # gpui::actions!(calculator, [...]) (22 actions) + KeyBinding list (0-9, ., + - * /, enter, =, backspace, delete, escape, f9, %, ctrl-c/cmd-c)
src/gpui_app/window.rs                  # opens the 340×540 centered window (is_resizable: false), mounts CalculatorView, focuses it at launch
src/common/mod.rs, theme.rs             # WINDOW_WIDTH/HEIGHT (f32) + COLOR_* (u32 hex) constants in one place
src/common/error.rs                     # CalcError enum (DivisionByZero, NumberTooLong, InvalidNumber) + to_user_message() (+1 test; only InvalidNumber has #[allow(dead_code)])
src/features/mod.rs                     # groups features; only "calculator" so far
src/features/calculator/mod.rs          # declares display, keypad, model, repository, service, view
src/features/calculator/model.rs        # Operator, CalcInput, HistoryEntry, CalculatorState (+ Default)
src/features/calculator/repository.rs   # add_history_entry, get_recent_history, clear_history; capped at 20 (+3 tests)
src/features/calculator/service.rs      # handle_input() + per-input handlers + format_number_for_screen() + visible_display_text(), pure Rust (+23 tests; overflow -> NumberTooLong)
src/features/calculator/view.rs         # CalculatorView, press_button, grab_focus_handle, Focusable, Render root div, render_history_toggle/drawer, wire_keyboard_actions/wire_single_action
src/features/calculator/display.rs      # impl CalculatorView block: render_display() panel (uses service::visible_display_text)
src/features/calculator/keypad.rs       # impl CalculatorView block: render_button() + render_keypad_row() + 5×4 render_keypad()
plan/calculator-rust.txt                # full spec: architecture, feature specs, coding rules (section 7 = roadmap, all 15 [x])
plan/step_by_step_micro_task_roadmap.md # micro-task roadmap (no checkboxes; execution order guide)
```

## Conventions (from `plan/calculator-rust.txt`, strict rules)

- **Dependencies:** ONLY `gpui` and `gpui_platform` in `[dependencies]`. No `serde`,
  `meval`, `anyhow`, `uuid`, or any math/parse crates.
- **Layer separation:** `model.rs`, `service.rs`, `repository.rs`, `common/error.rs` must
  NEVER import `gpui::*` or `gpui_platform::*`. Flow: view → service → repository only;
  no arithmetic inside `.on_click()` closures.
- **Naming:** plain everyday words; no cryptic abbreviations (`acc`, `lhs`, `ctx` are
  banned; GPUI's standard `cx` callback parameter is accepted). Functions read like
  action sentences: `handle_digit_press()`, `clear_everything()`.
- **Comments:** every `.rs` file starts with `// WHAT THIS FILE DOES: ...`; inline comments
  in plain conversational English explaining "why", no compiler jargon.
- **Style:** linear step-by-step code; no 3+ chained combinators or clever one-liners;
  functions stay under ~35 lines; split `view.rs` into `display.rs`/`keypad.rs` past ~250 lines.
- **Types:** no explicit lifetimes in struct/function signatures; owned `String`/`Vec<T>`;
  no `unsafe`, no `macro_rules!`, no `Box<dyn ...>` trait objects.
- **Errors:** never `.unwrap()`/`.expect()` on parsing or user input — use
  `.parse::<f64>().unwrap_or(0.0)` or `match`. Division by zero must set an
  `error_message`, never panic.
- **GPUI strings:** don't `.clone()` the whole `CalculatorState`; convert only individual
  text fields via `SharedString::from(...)`.
- **Keyboard input (GPUI 5-link chain):** all five must be wired or keys silently do
  nothing — `FocusHandle` field, `impl Focusable`, `.track_focus()` on root div,
  `.on_action(cx.listener(...))`, and `window.focus(...)` at startup. All five are
  currently wired; when adding a new key action, touch every link again. The actual
  focus call in `window.rs` is `window.focus(&view.read(cx).grab_focus_handle(), cx)`.
  All 22 declared actions in
  `actions.rs` are bound and handled (`Delete` = `ClearEntry`, `F9` = `ToggleSign`);
  when adding a new action, wire both its keybinding and its `.on_action` listener.
  The 22 listeners live in `view.rs::wire_keyboard_actions()` and are attached to
  the root div there.

## Gotchas

- Package name is `calculator-rust`, edition 2024, and deps are pinned to `=0.3.0`
  (`gpui_platform` with `features = ["font-kit", "wayland", "x11"]`); both plan files
  now match `Cargo.toml`.
- `window.rs` passes `is_resizable: false` to `WindowOptions`, which on Windows removes
  the resize border and the maximize button; the window stays at 340×540 (`WINDOW_WIDTH` /
  `WINDOW_HEIGHT` in `common/theme.rs`) and can only be moved, minimized, or closed.
- `gpui_platform` enables the Linux x11/wayland features, while this workspace builds and
  runs on Windows (CI is `windows-latest`); the `cmd-c` keybinding is in place for
  macOS-style shortcuts.
- `cargo run` opens a real GPU window (gpui_platform with x11/wayland features) — it needs
  a display and will not run headless. Verified once by launching under a 15 s timeout:
  the process stayed alive the whole time (killed with exit 143), which is the expected
  "window opened" signal. For automated verification prefer `cargo check`/`cargo test`.
- `display.rs` and `keypad.rs` contain `impl CalculatorView` blocks that live outside
  `view.rs`. `render_display`, `render_keypad`, and `press_button` are `pub(super)`, and the
  `state` field is `pub(super)` so those sibling files can use them — keep that visibility
  when refactoring. Helpers are private unless needed by a sibling file: `render_button` and
  `render_keypad_row` are private to `keypad.rs`; the history helpers in `view.rs`
  (`render_history_lines`, `render_clear_history_button`, `render_history_toggle`,
  `render_history_drawer`) and the keyboard helpers (`wire_keyboard_actions`,
  `wire_single_action`) are private to `view.rs`.
- History is appended at the end of `state.history` (oldest first, newest last); the drawer
  shows entries newest first at the top inside a scrollable 100 px-high list; `C`/Escape
  (`clear_everything`) and `CE` leave history alone, while the "Clear History" drawer button
  calls `repository::clear_history` — it does not reset `next_history_id`, so IDs keep counting up.
- History is capped at 20 entries (`MAX_HISTORY_ITEMS` in repository.rs); the 15-character
  display cap (`MAX_DISPLAY_LENGTH` in service.rs) is enforced on digit entry, decimal
  points, and adding a minus sign, and formatted results stay at 15 characters or fewer
  (fixed-decimal shortening, then scientific notation; values with `abs() < 0.000001` skip
  straight to scientific notation, and non-finite calculation results become
  `CalcError::NumberTooLong`); state defaults (display starts at `"0"`) are specified in
  section 3 of the plan file.
- The keypad rows use `flex_1()` so the grid stretches to fill whatever height is left below
  the display and history drawer; with the drawer open the buttons shrink instead of pushing
  the grid out of the window.
- The history drawer is toggled by the "History"/"Hide History" button rendered by
  `render_history_toggle()` in `view.rs`; Ctrl/Cmd+C copies the visible display text (including an error message) to
  the clipboard via `service::visible_display_text`. When an error is showing, the error
  text replaces the big display number in red (`display.rs`), while `expression_preview`
  stays as-is.
- Toolchain observed in this workspace: `cargo 1.100.0`, `rustc 1.100.0`. There is no
  `rust-toolchain.toml`, `Makefile`, or extra Cargo features. `README.md`, `LICENSE` (MIT),
  and `.github/workflows/ci.yml` (Windows CI: `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`; no GUI launch) exist.
  `cargo check --offline` works now only because deps are already in `target/`; a clean
  machine needs network access to fetch the pinned GPUI crates.
- The repo tracks `origin` (`github.com/Satria-WS/calculator-rust`) on `master`; `/target` is
  the only ignore rule.
