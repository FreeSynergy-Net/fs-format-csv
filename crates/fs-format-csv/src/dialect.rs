//! The separator of the fields.
//!
//! Pattern: Closed set – the three separators the formats of this package use; the media type and the ending belong to the declaration, not here.

/// How the fields of a line are separated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// A comma (`text/csv`, RFC 4180).
    Comma,
    /// A semicolon (the CSV of programs in countries that write the decimal comma).
    Semicolon,
    /// A tab (`text/tab-separated-values`).
    Tab,
}

impl Dialect {
    /// The separator byte.
    #[must_use]
    pub const fn separator(self) -> u8 {
        match self {
            Self::Comma => b',',
            Self::Semicolon => b';',
            Self::Tab => b'\t',
        }
    }
}
