# Changelog

## 0.1.0

Working version, only lightly tested, may change.

- **Added (AI help, Claude Sonnet 5.5): the CSV format package.** `read_csv(bytes, dialect, limits) -> Table`, `write_csv(&table, dialect, limits) -> bytes`, `Table::new` (the same checks for a table built by hand), dialects comma, semicolon and tab, a byte order mark is dropped, cells stay text, limits (bytes, rows, columns, cell bytes) always told by the caller, refusals as words (`csv-too-long`, `csv-not-utf8`, `csv-malformed`, `csv-no-header`, `csv-header-empty`, `csv-header-twice`, `csv-ragged`, `csv-too-many-rows`, `csv-too-wide`, `csv-cell-too-long`, `csv-nul-character`).
