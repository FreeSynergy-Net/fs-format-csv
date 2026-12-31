# fs-format-csv

CSV (RFC 4180) and its tab and semicolon variants as a format package of the table: bytes in, a checked rectangular table of text cells out, and back. Cells stay text (a formula read from a file is text, never evaluated); every limit is told by the caller; every refusal is a stable word; the writer writes one canonical text (CRLF, quotes only where needed). Over the foreign `csv` crate, used as it is and pinned. Written with AI help (Claude Sonnet 5.5).
