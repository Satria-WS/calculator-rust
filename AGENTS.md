# AGENTS.md — calculator-rust

## Project Overview

A GPUI desktop calculator (340×540 px window) built in pure Rust, with mouse and keyboard
input, a history drawer, and clipboard copy. The architecture (see `plan/`) is a 4-layer
layout: `main.rs` entry point, `gpui_app/` (window + keyboard wiring), `common/`
(theme + error types), and `features/calculator/` (model, repository, service, view).
The math engine must be 100% pure Rust with zero GPUI imports so it is testable without a GUI.

**Current state:** the roadmap is fully executed and every checkbox in
`plan/calculator-rust.txt` section 7 is marked `[x]`. The build is clean:
`cargo check` and `cargo clippy` produce zero warnings, and `cargo test` passes 17 tests
(3 in repository.rs, 13 in service.rs, 1 in error.rs). Keyboard input is wired through
the full 5-link GPUI chain (actions + keybindings in `gpui_app/actions.rs`,
`track_focus` + `on_action` on the root div in `view.rs`, `window.focus` at launch in
`window.rs`). `view.rs` was split into `display.rs`/`keypad.rs` per the 250-line rule.
Note: two `CalcError` variants (`NumberTooLong`, `InvalidNumber`) are reserved labels
marked `#[allow(dead_code)]` — nothing constructs them yet. One action out of the 21
declared in `actions.rs` is not wired: `ToggleSign` has no keybinding or listener.

## Commands

```bash
cargo check          # verify the project compiles (run after every task)
cargo run            # launch the native window (needs a display; GPUI)
cargo test           # run the 17 unit tests (all pure Rust, no GUI needed)
cargo test test_name # run a single test by name filter, e.g. `cargo test basic_addition`
cargo clippy         # lint (must stay at zero warnings)
```

Toolchain in use: rustc/cargo 1.100.0, edition 2024 (set in `Cargo.toml`; the plan
documents have been aligned to match).

## Code Layout

`src/` is 1293 lines total; `service.rs` (523 lines) is the biggest file.

```
Cargo.toml                              # package name "calculator-rust", edition 2024; deps pinned: gpui = "=0.3.0", gpui_platform = "=0.3.0" (font-kit, wayland, x11)
Cargo.lock                              # already resolved (gpui 0.3.0 present)
.gitignore                              # ignores /target only
src/main.rs                             # boots the app: register_keybindings, open_calculator_window, cx.activate(true)
src/gpui_app/mod.rs                     # re-exports open_calculator_window + register_keybindings
src/gpui_app/actions.rs                 # gpui::actions!(calculator, [...]) + KeyBinding list (0-9, ., + - * /, enter, =, backspace, escape, %, ctrl-c/cmd-c)
src/gpui_app/window.rs                  # opens the 340×540 centered window, mounts CalculatorView, focuses it at launch
src/common/mod.rs, theme.rs             # WINDOW_WIDTH/HEIGHT (f32) + COLOR_* (u32 hex) constants in one place
src/common/error.rs                     # CalcError enum (DivisionByZero, NumberTooLong, InvalidNumber) + to_user_message() (+1 test)
src/features/mod.rs                     # groups features; only "calculator" so far
src/features/calculator/mod.rs          # declares display, keypad, model, repository, service, view
src/features/calculator/model.rs        # Operator, CalcInput, HistoryEntry, CalculatorState (+ Default)
src/features/calculator/repository.rs   # add_history_entry, get_recent_history, clear_history; capped at 20 (+3 tests)
src/features/calculator/service.rs      # handle_input() + per-input handlers + format_number_for_screen(), pure Rust (+13 tests)
src/features/calculator/view.rs         # CalculatorView, press_button, grab_focus_handle, Focusable, Render root div, history toggle/drawer/clear button
src/features/calculator/display.rs      # impl CalculatorView block: render_display() panel
src/features/calculator/keypad.rs       # impl CalculatorView block: render_button() + 5×4 render_keypad()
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
  functions under ~35 lines; split `view.rs` into `display.rs`/`keypad.rs` past ~250 lines.
  Two handlers already exceed that guideline: `handle_operator_press()` (~57 lines) and
  `handle_equals_press()` (~47 lines), both in `service.rs`.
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
  focus call in `window.rs` is `window.focus(&view.read(cx).grab_focus_handle(), cx)`
  (not `focus_handle(cx)` as the plan text says).

## Gotchas

- Package name is `calculator-rust`, edition 2024, and deps are pinned to `=0.3.0`
  (`gpui_platform` with `features = ["font-kit", "wayland", "x11"]`); both plan files
  now match `Cargo.toml`.
- `gpui_platform` pulls x11/wayland features, so this is effectively a Linux-targeted build;
  the `cmd-c` keybinding is in place for macOS-style shortcuts.
- `cargo run` opens a real GPU window (gpui_platform with x11/wayland features) — it needs
  a display and will not run headless. Verified once by launching under a 15 s timeout:
  the process stayed alive the whole time (killed with exit 143), which is the expected
  "window opened" signal. For automated verification prefer `cargo check`/`cargo test`.
- `display.rs` and `keypad.rs` contain `impl CalculatorView` blocks that live outside
  `view.rs`. `render_display`, `render_keypad`, and `press_button` are `pub(super)`, and the
  `state` field is `pub(super)` so those sibling files can use them — keep that visibility
  when refactoring. `render_button` is private to `keypad.rs`, and the history helpers in
  `view.rs` (`render_history_lines`, `render_clear_history_button`) are private to `view.rs`.
- The `ToggleSign` action is declared in `gpui_app/actions.rs` but has no `KeyBinding` and no
  `.on_action` listener in `view.rs` — `+/-` is mouse-only today. All other declared actions
  are both bound and handled.
- History is appended at the end of `state.history` (oldest first, newest last) and the drawer
  renders that order; `C`/Escape (`clear_everything`) and `CE` leave history alone, while the
  "Clear History" drawer button calls `repository::clear_history` — it does not reset
  `next_history_id`, so IDs keep counting up.
- History is capped at 20 entries (`MAX_HISTORY_ITEMS` in repository.rs); display input is
  capped at 15 characters (`MAX_DISPLAY_LENGTH` in service.rs); state defaults (display
  starts at `"0"`) are specified in section 3 of the plan file.
- The history drawer is toggled by the "History"/"Hide History" button rendered in
  `view.rs`; Ctrl/Cmd+C copies the current display to the clipboard. When an error is showing,
  the error text replaces the big display number in red (`display.rs`), while
  `expression_preview` stays as-is.
- Toolchain observed in this workspace: `cargo 1.100.0`, `rustc 1.100.0`. There is no
  README, CI config (`.github/` does not exist), `rust-toolchain.toml`, `Makefile`, or extra
  Cargo features. `cargo check --offline` works now only because deps are already in
  `target/`; a clean machine needs network access to fetch the pinned GPUI crates.
- No git commits exist yet (`git log` fails with "does not have any commits yet"); everything
  is untracked, and `/target` is the only ignore rule.
