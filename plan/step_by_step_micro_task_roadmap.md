# STEP-BY-STEP EXECUTION PLANNING (MICRO-TASK ROADMAP)
**Project:** GPUI Desktop Calculator (Pure Rust Core Edition)  
**Target Executor:** Local AI Coding Agent (e.g., Qwen4-35B-A3B) & Junior Developers  
**Rule of Execution:** Complete **ONE task at a time**. Do NOT move to the next task until the current task compiles (`cargo check` / `cargo test`) with zero errors.

---

## PHASE 1: Project Setup, Theme & Empty GPUI Window
> **Goal:** Get a native GPUI desktop window opening on screen before writing any calculator logic.

### [Task 1.1] Initialize Cargo Project & Pin `Cargo.toml`
* **Target File:** `Cargo.toml`
* **Action:** Initialize the binary crate (`cargo new calculator-rust`) and configure `[dependencies]` with exact pinned versions and the native platform features:
  ```toml
  [package]
  name = "calculator-rust"
  version = "0.1.0"
  edition = "2024"

  [dependencies]
  gpui = "=0.3.0"
  gpui_platform = { version = "=0.3.0", features = ["font-kit", "wayland", "x11"] }
  ```
* **Constraints:** Do NOT add any other crates (`serde`, `meval`, `anyhow`, `uuid`, etc.).
* **Verify:** Run `cargo check` and confirm dependencies resolve cleanly.

### [Task 1.2] Create Shared Theme Constants
* **Target File:** `src/common/theme.rs` (and export via `src/common/mod.rs`)
* **Action:** Define plain hex color constants (`u32`) and window dimension constants using everyday names:
  * `WINDOW_WIDTH: f32 = 340.0`
  * `WINDOW_HEIGHT: f32 = 540.0`
  * `COLOR_BACKGROUND`, `COLOR_DISPLAY_BG`, `COLOR_NUMBER_BTN`, `COLOR_OPERATOR_BTN`, `COLOR_ACTION_BTN`, `COLOR_TEXT_PRIMARY`, `COLOR_TEXT_MUTED`, `COLOR_ERROR`.
* **Constraints:** Pure constants only; no complex structs or lifetimes.
* **Verify:** Run `cargo check`.

### [Task 1.3] Create Minimal Window Launcher & Entry Point
* **Target Files:** `src/gpui_app/window.rs`, `src/gpui_app/mod.rs`, `src/main.rs`
* **Action:**
  1. In `window.rs`, write `open_calculator_window(cx: &mut App)` that opens a fixed-size `340 × 540` px window rendering a placeholder `div()` with `COLOR_BACKGROUND` and text `"Calculator Loading..."`.
  2. In `main.rs`, initialize `gpui_platform::application().run(|cx| { open_calculator_window(cx); })` (in the finished app `register_keybindings(cx)` runs before opening the window and `cx.activate(true)` runs after).
* **Constraints:** Add `// WHAT THIS FILE DOES:` comment at the top of each file.
* **Verify:** Run `cargo run` and confirm the native window opens and closes cleanly.

---

## PHASE 2: Pure Rust Core Data Models & Storage
> **Goal:** Define all data structures and history storage in 100% Pure Rust (`std` only) with zero GPUI imports.

### [Task 2.1] Create Calculator Error Enum
* **Target File:** `src/common/error.rs` (export in `src/common/mod.rs`)
* **Action:** Define a simple `CalcError` enum with `#[derive(Debug, Clone, PartialEq)]`:
  * `DivisionByZero`
  * `NumberTooLong`
  * `InvalidNumber`
  * Implement a helper method `pub fn to_user_message(&self) -> String` returning plain English messages (e.g., `"Cannot divide by zero"`).
* **Constraints:** Zero `gpui` imports. No `.unwrap()`. `NumberTooLong` is raised when a calculation overflows; only `InvalidNumber` is a reserved label marked `#[allow(dead_code)]`.
* **Verify:** Run `cargo check`.

### [Task 2.2] Create Core Domain Models (`Operator`, `CalcInput`, `HistoryEntry`, `CalculatorState`)
* **Target File:** `src/features/calculator/model.rs` (and export via `src/features/calculator/mod.rs`, `src/features/mod.rs`)
* **Action:** Define plain owned Rust types:
  1. `Operator` enum (`Add`, `Subtract`, `Multiply`, `Divide`) with a `pub fn symbol(&self) -> &'static str` method (`"+"`, `"−"`, `"×"`, `"÷"`).
  2. `CalcInput` enum (`Digit(char)`, `Decimal`, `Op(Operator)`, `Equals`, `ClearAll`, `ClearEntry`, `Backspace`, `ToggleSign`, `Percent`).
  3. `HistoryEntry` struct (`id: u64`, `expression: String`, `result: String`).
  4. `CalculatorState` struct (`current_display: String`, `expression_preview: String`, `first_number: Option<f64>`, `selected_operator: Option<Operator>`, `start_fresh_number: bool`, `error_message: Option<String>`, `next_history_id: u64`, `history: Vec<HistoryEntry>`) + `impl Default for CalculatorState` starting with `current_display: "0".to_string()`.
* **Constraints:** Zero `gpui` imports. No lifetime parameters (`<'a>`).
* **Verify:** Run `cargo check`.

### [Task 2.3] Create In-Memory History Repository
* **Target File:** `src/features/calculator/repository.rs` (export in `src/features/calculator/mod.rs`)
* **Action:** Write 3 short, linear functions that operate on `&mut CalculatorState` or `&CalculatorState`:
  1. `pub fn add_history_entry(state: &mut CalculatorState, expression: String, result: String)` — increments `state.next_history_id`, pushes a new `HistoryEntry`, and trims old entries if `state.history.len() > 20`.
  2. `pub fn get_recent_history(state: &CalculatorState) -> &[HistoryEntry]`
  3. `pub fn clear_history(state: &mut CalculatorState)`
* **Constraints:** Zero `gpui` imports. Keep every function under 20 lines.
* **Verify:** Run `cargo check`.

---

## PHASE 3: Pure Rust Math Engine & Unit Tests (`service.rs`)
> **Goal:** Build and test 100% of the calculator's math rules in isolation before building any UI buttons.

### [Task 3.1] Implement Number Formatting & Digit/Decimal Input Rules
* **Target File:** `src/features/calculator/service.rs` (export in `src/features/calculator/mod.rs`)
* **Action:** Write small, single-purpose helper functions:
  1. `pub fn format_number_for_screen(value: f64) -> String` — converts `f64` to string and strips trailing `.0` (e.g., `4.0` -> `"4"`, `2.50` -> `"2.5"`).
  2. `fn handle_digit_press(state: &mut CalculatorState, digit: char)` — clears any `error_message`, replaces `"0"` instead of creating `"00"`, respects `start_fresh_number`, and ignores digits beyond 15 characters.
  3. `fn handle_decimal_press(state: &mut CalculatorState)` — starts `"0."` if `start_fresh_number` is true, and blocks adding a second `'.'` if one already exists.
* **Constraints:** Step-by-step linear code; no iterator chaining; zero `gpui` imports.
* **Verify:** Run `cargo check`.

### [Task 3.2] Implement Editing & Unary Operations (`ClearAll`, `ClearEntry`, `Backspace`, `ToggleSign`, `Percent`)
* **Target File:** `src/features/calculator/service.rs`
* **Action:** Add helper functions:
  1. `fn clear_everything(state: &mut CalculatorState)` — resets `current_display`, `expression_preview`, `first_number`, `selected_operator`, `start_fresh_number`, and `error_message` while keeping `state.history` and `state.next_history_id` intact (do not reset with `CalculatorState::default()`, or history IDs would restart from 1).
  2. `fn clear_current_entry(state: &mut CalculatorState)` — sets `current_display = "0".to_string()` and clears `error_message`.
  3. `fn handle_backspace(state: &mut CalculatorState)` — removes the last character; if empty or `"-"` remains, resets to `"0"`.
  4. `fn handle_toggle_sign(state: &mut CalculatorState)` — toggles leading `"-"` on `current_display` (ignored when `"0"`).
  5. `fn handle_percent(state: &mut CalculatorState)` — divides current number by `100.0` and formats it.
* **Constraints:** Never use `.unwrap()` on `.parse::<f64>()`; use `.unwrap_or(0.0)`.
* **Verify:** Run `cargo check`.

### [Task 3.3] Implement Binary Arithmetic (`Op`, `Equals`) & Main Router `handle_input`
* **Target File:** `src/features/calculator/service.rs`
* **Action:**
  1. Write `fn calculate_two_numbers(first: f64, second: f64, operator: Operator) -> Result<f64, CalcError>` — returns `Err(CalcError::DivisionByZero)` when `operator == Operator::Divide && second == 0.0`.
  2. Write `fn handle_operator_press(state: &mut CalculatorState, next_operator: Operator)` — if the user presses two operators in a row (`start_fresh_number == true`), simply updates `selected_operator` without recalculating. Otherwise evaluates pending operation or stores `first_number`.
  3. Write `fn handle_equals_press(state: &mut CalculatorState)` — computes the answer, updates `current_display` and `expression_preview`, and saves the equation via `repository::add_history_entry(...)`. On `CalcError`, sets `state.error_message`.
  4. Write the single public entry point: `pub fn handle_input(state: &mut CalculatorState, input: CalcInput)`.
* **Constraints:** Keep every function under 35 lines with plain comments explaining each step.
* **Verify:** Run `cargo check`.

### [Task 3.4] Write Pure Rust Unit Tests for All Math & Edge Cases
* **Target File:** `src/features/calculator/service.rs` (`#[cfg(test)] mod tests`)
* **Action:** Write clear unit tests covering:
  1. Basic addition, subtraction, multiplication, and division (`12 + 8 = 20`).
  2. Chained operations (`5 + 3 × 2` sequential evaluation).
  3. Consecutive operator replacement (`9 + × 2 = 18`).
  4. Decimal point protection (`1 . 2 . 3` -> `"1.23"`).
  5. Leading zero protection (`0 0 7` -> `"7"`).
  6. Division by zero (`8 ÷ 0 =` sets `error_message` and recovers cleanly when pressing `5` next).
  7. Backspace, Clear Entry (`CE`), Clear All (`C`), Toggle Sign (`+/-`), and Percent (`%`).
* **Verify:** Run `cargo test` and confirm **100% of unit tests pass**.

---

## PHASE 4: GPUI View, Display & Keypad Grid (`view.rs`)
> **Goal:** Build the visual calculator interface and connect mouse clicks to `service::handle_input`.

### [Task 4.1] Create `CalculatorView` Struct with `Render` & `Focusable`
* **Target File:** `src/features/calculator/view.rs` (export in `src/features/calculator/mod.rs`)
* **Action:**
  1. Define `pub struct CalculatorView { state: CalculatorState, focus_handle: FocusHandle, show_history: bool }`.
  2. Implement `pub fn new(cx: &mut Context<Self>) -> Self` creating `focus_handle: cx.focus_handle()`.
  3. Implement `impl Focusable for CalculatorView`; in GPUI 0.3 the method is `fn focus_handle(&self, cx: &App) -> FocusHandle` and returns a clone of the stored handle (not a reference).
  4. Implement `fn press_button(&mut self, input: CalcInput, cx: &mut Context<Self>)` which calls `service::handle_input(&mut self.state, input)` and then `cx.notify()`.
* **Constraints:** Do NOT put any math formulas inside `view.rs`.
* **Verify:** Run `cargo check`.

### [Task 4.2] Build the Top Display Panel (`render_display`)
* **Target File:** `src/features/calculator/view.rs`
* **Action:** Write `fn render_display(&self) -> impl IntoElement`:
  * Convert `&self.state.expression_preview` and `&self.state.current_display` (or `error_message` if `Some`) into `SharedString` values.
  * Render a right-aligned vertical container showing the small muted preview line on top and the large primary number/error text below.
* **Constraints:** NEVER call `.clone()` on the whole `self.state` struct.
* **Verify:** Run `cargo check`.

### [Task 4.3] Build the 4×5 Keypad Grid (`render_keypad` & `render_button`)
* **Target File:** `src/features/calculator/view.rs`
* **Action:**
  1. Write `fn render_button(&self, label: &'static str, bg_color: u32, input: CalcInput, cx: &mut Context<Self>) -> impl IntoElement` with `.hover()`, `.active()`, and `.on_click(cx.listener(move |view, _event, _window, cx| { view.press_button(input, cx); }))`.
  2. Write `fn render_keypad(&self, cx: &mut Context<Self>) -> impl IntoElement` assembling the 5 rows × 4 columns using GPUI flexbox (`flex()`, `flex_col()`, `flex_1()`):
     * Row 1: `C`, `CE`, `%`, `÷`
     * Row 2: `7`, `8`, `9`, `×`
     * Row 3: `4`, `5`, `6`, `−`
     * Row 4: `1`, `2`, `3`, `+`
     * Row 5: `+/-`, `0`, `.`, `=`
  3. Update `src/gpui_app/window.rs` to mount `cx.new(CalculatorView::new)` as the root view.
* **Constraints:** Split `render_display` / `render_keypad` into separate files (`display.rs`, `keypad.rs`) if `view.rs` exceeds ~250 lines. (In the finished code this split was applied: the helpers live in `display.rs` and `keypad.rs`, and `view.rs` stays under the ~250-line limit.)
* **Verify:** Run `cargo run` and test clicking every button with the mouse.

---

## PHASE 5: Keyboard Shortcuts, Clipboard & History Drawer
> **Goal:** Connect the 5-link GPUI keyboard focus chain, copy-to-clipboard, and history view.

### [Task 5.1] Define GPUI Keyboard Actions & Keybindings
* **Target File:** `src/gpui_app/actions.rs` (export in `src/gpui_app/mod.rs`)
* **Action:**
  1. Declare unit actions using `gpui::actions!(calculator, [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Decimal, Add, Subtract, Multiply, Divide, Equals, Backspace, ClearAll, ClearEntry, ToggleSign, Percent, CopyResult]);`.
  2. Write `pub fn register_keybindings(cx: &mut App)` binding keys (`"0"`..`"9"`, `"."`, `"+"`, `"-"`, `"*"`, `"/"`, `"enter"`, `"="`, `"backspace"`, `"delete"`, `"escape"`, `"f9"`, `"%"`, `"ctrl-c"`, `"cmd-c"`) to those actions.
  3. Call `register_keybindings(cx)` inside `src/main.rs` before opening the window.
* **Note:** `ToggleSign` is bound to `f9` and `ClearEntry` is bound to `delete`, so every declared action has both a keybinding and an `.on_action` listener.
* **Verify:** Run `cargo check`.

### [Task 5.2] Connect the 5-Link Keyboard Focus Chain & Clipboard Copy
* **Target Files:** `src/features/calculator/view.rs`, `src/gpui_app/window.rs`
* **Action:**
  1. Attach `.track_focus(&self.focus_handle)` to the root `div()` in `CalculatorView::render`.
  2. Attach `.on_action(cx.listener(...))` handlers on the root `div()` mapping each action to `view.press_button(...)`, and `CopyResult` to `cx.write_to_clipboard(ClipboardItem::new_string(service::visible_display_text(&view.state)))` so the visible display text (including an error message) is copied.
  3. In `window.rs`, grab the handle with `view.read(cx).grab_focus_handle()` and call `window.focus(&focus_handle, cx)` immediately after creating `CalculatorView` so typing works on launch without clicking first.
* **Verify:** Run `cargo run` and type `12 + 8` followed by `Enter` on your keyboard without touching the mouse.

### [Task 5.3] Add Optional Collapsible History Drawer & Final Code Audit
* **Target File:** `src/features/calculator/view.rs`
* **Action:**
  1. Add a small `"History"` toggle button in the top bar that flips `self.show_history` and calls `cx.notify()`.
  2. When `self.show_history` is true, render entries from `repository::get_recent_history(&self.state)` newest first and a `"Clear History"` button calling `repository::clear_history(&mut self.state)`.
  3. Audit all `.rs` files to verify:
     * Top-of-file `// WHAT THIS FILE DOES:` comment exists on every file.
     * Zero `gpui` imports inside `model.rs`, `service.rs`, `repository.rs`, or `error.rs`.
     * Zero `.unwrap()` calls on user input or parsing.
     * All declared actions are both bound and wired; the 15-character display cap is enforced on digit, decimal, and sign input and formatted results stay within 15 characters; only `CalcError::InvalidNumber` remains a reserved unused label.
* **Verify:** Run `cargo test` and `cargo clippy` and confirm zero errors and zero warnings.