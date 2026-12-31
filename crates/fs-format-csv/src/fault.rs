//! The refusals of the reader and the writer.
//!
//! Pattern: Closed set of words – each refusal has one stable word; the text shown to a person comes from the caller's texts, and a refusal never
//! quotes the input.

/// Why a text was not read or a table not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvFault {
    /// The bytes are longer than the limit (refused before they are parsed).
    TooLong,
    /// The bytes are not UTF-8.
    NotUtf8,
    /// The text is not CSV (an unclosed quote, a quote inside an unquoted field).
    Malformed,
    /// There is no header line.
    NoHeader,
    /// A header cell is empty.
    HeaderEmpty,
    /// Two header cells are the same.
    HeaderTwice,
    /// A line has more or fewer cells than the header.
    Ragged,
    /// More lines than the limit.
    TooManyRows,
    /// More columns than the limit.
    TooWide,
    /// A cell is longer than the limit.
    CellTooLong,
    /// A cell holds a NUL character.
    NulCharacter,
}

impl CsvFault {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::TooLong => "csv-too-long",
            Self::NotUtf8 => "csv-not-utf8",
            Self::Malformed => "csv-malformed",
            Self::NoHeader => "csv-no-header",
            Self::HeaderEmpty => "csv-header-empty",
            Self::HeaderTwice => "csv-header-twice",
            Self::Ragged => "csv-ragged",
            Self::TooManyRows => "csv-too-many-rows",
            Self::TooWide => "csv-too-wide",
            Self::CellTooLong => "csv-cell-too-long",
            Self::NulCharacter => "csv-nul-character",
        }
    }
}
