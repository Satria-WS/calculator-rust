// WHAT THIS FILE DOES: Lists the things that can go wrong inside the calculator's
// math (like dividing by zero) and turns each problem into a friendly, plain
// English message the user can actually read.

// The different problems the calculator can run into. Each one is a simple label —
// no extra data attached — so checking for them later is easy.
#[derive(Debug, Clone, PartialEq)]
pub enum CalcError {
    // The user tried to divide by zero, like 8 ÷ 0.
    DivisionByZero,
    // The number being typed got too long to show on screen.
    // (Kept as a reserved label per the spec; nothing raises it yet.)
    #[allow(dead_code)]
    NumberTooLong,
    // Something the user typed could not be read as a number.
    // (Kept as a reserved label per the spec; nothing raises it yet.)
    #[allow(dead_code)]
    InvalidNumber,
}

impl CalcError {
    // Translates a problem into a short message a user can understand.
    pub fn to_user_message(&self) -> String {
        // Look at which problem we have and pick the matching friendly text.
        match self {
            CalcError::DivisionByZero => "Cannot divide by zero".to_string(),
            CalcError::NumberTooLong => "That number is too long".to_string(),
            CalcError::InvalidNumber => "That number isn't valid".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each problem should have its own readable message.
    #[test]
    fn errors_have_friendly_messages() {
        assert_eq!(
            CalcError::DivisionByZero.to_user_message(),
            "Cannot divide by zero"
        );
        assert_eq!(
            CalcError::NumberTooLong.to_user_message(),
            "That number is too long"
        );
        assert_eq!(
            CalcError::InvalidNumber.to_user_message(),
            "That number isn't valid"
        );
    }
}