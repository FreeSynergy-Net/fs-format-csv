//! The writer: a checked [`Table`] to its one canonical bytes.
//!
//! Pattern: Canonical writer – only a checked table goes in; the lines end with CRLF (RFC 4180), a field is quoted only when it must be, no byte
//! order mark, so the same table in the same dialect always gives the same bytes and the reader reads them back to an equal table.

use crate::{CsvFault, Dialect, Limits, Table};

/// Writes `table` in `dialect`.
///
/// # Errors
///
/// [`CsvFault::TooLong`]: the bytes would be over the limit (they could not be read back).
pub fn write_csv(table: &Table, dialect: Dialect, limits: Limits) -> Result<Vec<u8>, CsvFault> {
    let limits = limits.clamped();
    let mut writer = csv::WriterBuilder::new()
        .delimiter(dialect.separator())
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    writer
        .write_record(table.header())
        .map_err(|_| CsvFault::Malformed)?;
    for row in table.rows() {
        writer.write_record(row).map_err(|_| CsvFault::Malformed)?;
    }
    let bytes = writer.into_inner().map_err(|_| CsvFault::Malformed)?;
    if bytes.len() > limits.bytes {
        return Err(CsvFault::TooLong);
    }
    Ok(bytes)
}
