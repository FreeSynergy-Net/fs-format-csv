//! The checked table: a header and rows of text cells, every row as wide as the header.
//!
//! Pattern: Value object – plain checked data with read-only accessors; only the reader builds it from bytes, and `Table::new` checks the same rules.

use crate::{CsvFault, Limits};

/// A header and rows of text cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Builds a table: the header has no empty and no repeated cell, every row is as wide as the header, nothing is over the limits.
    ///
    /// # Errors
    ///
    /// [`CsvFault`]: `NoHeader`, `HeaderEmpty`, `HeaderTwice`, `Ragged`, `TooManyRows`, `TooWide`, `CellTooLong` or `NulCharacter`.
    pub fn new(
        header: Vec<String>,
        rows: Vec<Vec<String>>,
        limits: Limits,
    ) -> Result<Self, CsvFault> {
        let limits = limits.clamped();
        if header.is_empty() {
            return Err(CsvFault::NoHeader);
        }
        if header.len() > limits.columns {
            return Err(CsvFault::TooWide);
        }
        if rows.len() > limits.rows {
            return Err(CsvFault::TooManyRows);
        }
        for (at, cell) in header.iter().enumerate() {
            if cell.is_empty() {
                return Err(CsvFault::HeaderEmpty);
            }
            if header[..at].contains(cell) {
                return Err(CsvFault::HeaderTwice);
            }
        }
        for row in &rows {
            if row.len() != header.len() {
                return Err(CsvFault::Ragged);
            }
        }
        for cell in header.iter().chain(rows.iter().flatten()) {
            if cell.len() > limits.cell_bytes {
                return Err(CsvFault::CellTooLong);
            }
            if cell.contains('\0') {
                return Err(CsvFault::NulCharacter);
            }
        }
        Ok(Self { header, rows })
    }

    /// The header cells.
    #[must_use]
    pub fn header(&self) -> &[String] {
        &self.header
    }

    /// The rows after the header.
    #[must_use]
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }
}
