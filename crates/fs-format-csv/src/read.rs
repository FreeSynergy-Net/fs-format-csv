//! The reader: bytes to a checked [`Table`].
//!
//! Pattern: Strict reader – the size is checked before the parser runs, the parser (the foreign `csv` crate) reads plain records, and the table is
//! built through the same checks as any other table; the first fault is returned as a stable word.

use crate::{CsvFault, Dialect, Limits, Table};

/// Reads CSV bytes (an UTF-8 byte order mark is dropped) in `dialect` to a table whose first line is the header.
///
/// # Errors
///
/// [`CsvFault`]: the bytes are over the limit or not UTF-8, the text is not CSV, there is no header, or the table breaks a rule of
/// [`Table::new`].
pub fn read_csv(bytes: &[u8], dialect: Dialect, limits: Limits) -> Result<Table, CsvFault> {
    let limits = limits.clamped();
    if bytes.len() > limits.bytes {
        return Err(CsvFault::TooLong);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| CsvFault::NotUtf8)?;
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(dialect.separator())
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut lines: Vec<Vec<String>> = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|_| CsvFault::Malformed)?;
        // stop early on the cheap bounds, the full checks follow in `Table::new`
        if lines.len() > limits.rows.saturating_add(1) {
            return Err(CsvFault::TooManyRows);
        }
        if record.len() > limits.columns {
            return Err(CsvFault::TooWide);
        }
        lines.push(record.iter().map(str::to_owned).collect());
    }
    let mut lines = lines.into_iter();
    let header = lines.next().ok_or(CsvFault::NoHeader)?;
    Table::new(header, lines.collect(), limits)
}
