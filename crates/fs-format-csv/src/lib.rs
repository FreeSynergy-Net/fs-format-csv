//! CSV (RFC 4180) and its tab and semicolon variants as a format package of the table: bytes in, a checked rectangular [`Table`] of text cells out,
//! and back. The cells stay TEXT: nothing here types a value or evaluates a formula (`=SUM(A1:A3)` read from a file is the text `=SUM(A1:A3)`);
//! the module that owns the kind types the columns.
//!
//! Pattern: Strict reader and canonical writer over the foreign `csv` crate – every limit is told by the caller and cut down to a fixed ceiling of the crate, the limits are
//! checked BEFORE the parser runs where the size says so, the first fault is a stable word ([`CsvFault::word`]), and the writer writes one
//! canonical text (same table, same bytes).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![forbid(unsafe_code)]

mod dialect;
mod fault;
mod limits;
mod read;
mod table;
mod write;

pub use dialect::Dialect;
pub use fault::CsvFault;
pub use limits::{BYTES_MOST, CELL_BYTES_MOST, COLUMNS_MOST, Limits, ROWS_MOST};
pub use read::read_csv;
pub use table::Table;
pub use write::write_csv;
