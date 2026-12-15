// WHAT THIS FILE DOES: Manages the calculator's memory of finished
// calculations. It only touches the history list inside CalculatorState —
// adding new entries, listing them, or clearing them. All the math lives
// in service.rs instead. Pure Rust, zero GPUI imports.

use super::model::{CalculatorState, HistoryEntry};

// How many finished calculations we keep around. Once we go past this,
// the oldest entries get removed.
const MAX_HISTORY_ITEMS: usize = 20;

// Remembers one finished calculation, like "12 + 8 = 20". Gives it the next
// ID number, adds it to the list, and throws away the oldest entries if the
// list got too long.
pub fn add_history_entry(state: &mut CalculatorState, expression: String, result: String) {
    // Build the new entry using the state's counting ID.
    let entry = HistoryEntry {
        id: state.next_history_id,
        expression,
        result,
    };

    // Count up so the next entry gets the next ID.
    state.next_history_id += 1;

    // Add the new entry to the end of the list.
    state.history.push(entry);

    // If the list grew past the limit, drop the oldest entries at the front.
    while state.history.len() > MAX_HISTORY_ITEMS {
        state.history.remove(0);
    }
}

// Hands back the finished calculations so the history drawer can show them.
pub fn get_recent_history(state: &CalculatorState) -> &[HistoryEntry] {
    &state.history
}

// Wipes the whole history list. The counter keeps going so IDs stay unique.
pub fn clear_history(state: &mut CalculatorState) {
    state.history.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    // New entries should get counting IDs and land in the list.
    #[test]
    fn entries_get_ids_and_are_stored() {
        let mut state = CalculatorState::default();
        add_history_entry(&mut state, "12 + 8".to_string(), "20".to_string());
        add_history_entry(&mut state, "3 × 3".to_string(), "9".to_string());

        assert_eq!(state.history.len(), 2);
        assert_eq!(state.history[0].id, 1);
        assert_eq!(state.history[1].id, 2);
        assert_eq!(state.history[1].result, "9");
    }

    // The list should never hold more than 20 entries — the oldest drop off.
    #[test]
    fn history_is_capped_at_twenty() {
        let mut state = CalculatorState::default();
        for number in 1..=25 {
            add_history_entry(
                &mut state,
                format!("{} + 0", number),
                format!("{}", number),
            );
        }

        assert_eq!(state.history.len(), 20);
        // The oldest kept entry should be number 6 (1-5 were dropped).
        assert_eq!(state.history[0].id, 6);
    }

    // Clearing should empty the list but keep the ID counter moving.
    #[test]
    fn clearing_empties_history() {
        let mut state = CalculatorState::default();
        add_history_entry(&mut state, "1 + 1".to_string(), "2".to_string());
        clear_history(&mut state);

        assert!(get_recent_history(&state).is_empty());
        assert_eq!(state.next_history_id, 2);
    }
}