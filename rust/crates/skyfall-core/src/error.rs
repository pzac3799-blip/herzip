use std::fmt;

/// The error type shared by core operations.
///
/// Mirrors `SkyfallError` in `swift/Sources/SkyfallCore/Placeholder.swift`:
/// its display form is exactly the message supplied at construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkyfallError {
    message: String,
}

impl SkyfallError {
    /// Creates an error whose display text is `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The exact error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SkyfallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SkyfallError {}
