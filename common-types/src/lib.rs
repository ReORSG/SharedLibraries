//! Logical values for use after wire decoding and before domain-specific validation.
#![forbid(unsafe_code)]

mod enums;
mod numbers;
mod version;

pub use enums::*;
pub use numbers::*;
pub use version::Version;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidValue(pub &'static str);

impl std::fmt::Display for InvalidValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid {}", self.0)
    }
}

impl std::error::Error for InvalidValue {}
