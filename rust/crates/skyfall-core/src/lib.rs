//! OS-independent core Skyfall logic ported from the Swift reference.
//!
//! The Swift source under `swift/` remains the behavioural reference. This
//! crate must not depend on Windows, macOS, Swift or C ABI libraries.

pub mod error;
pub mod json;

pub use error::SkyfallError;
