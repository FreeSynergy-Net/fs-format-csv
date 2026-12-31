//! The bounds of one reading or writing.
//!
//! Pattern: Value object – the caller says every number from its settings profile, and every number is cut down to a fixed ceiling of the crate: a
//! caller may only lower the ceilings, never lift them.

/// The most bytes of a text, whatever the caller asks: 64 MiB.
pub const BYTES_MOST: usize = 64 * 1024 * 1024;
/// The most lines after the header, whatever the caller asks: one million.
pub const ROWS_MOST: usize = 1_000_000;
/// The most columns, whatever the caller asks.
pub const COLUMNS_MOST: usize = 1024;
/// The most bytes of one cell, whatever the caller asks: 1 MiB.
pub const CELL_BYTES_MOST: usize = 1024 * 1024;

/// What one reading or writing may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most bytes of the text.
    pub bytes: usize,
    /// The most lines after the header.
    pub rows: usize,
    /// The most columns.
    pub columns: usize,
    /// The most bytes of one cell.
    pub cell_bytes: usize,
}

impl Limits {
    /// The ceilings of the crate.
    pub const CEILING: Self = Self {
        bytes: BYTES_MOST,
        rows: ROWS_MOST,
        columns: COLUMNS_MOST,
        cell_bytes: CELL_BYTES_MOST,
    };

    /// The limits, each no higher than its ceiling.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            bytes: self.bytes.min(BYTES_MOST),
            rows: self.rows.min(ROWS_MOST),
            columns: self.columns.min(COLUMNS_MOST),
            cell_bytes: self.cell_bytes.min(CELL_BYTES_MOST),
        }
    }
}
