# Open work – fs-format-csv

- [ ] The format declaration (`FormatSpec` of fs-core-format: media types `text/csv` and `text/tab-separated-values`, endings, standard RFC 4180) and the entry in the format directory, once the directory reader for packages without the old shape exists.
- [ ] Other encodings than UTF-8 (a person's Windows-1252 file): refused today as `csv-not-utf8`; decide with the format cut whether a read-with-encoding option or a conversion step comes.
- [ ] Spreadsheet formula injection on export: a cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return is written as it is (RFC 4180) by this package. The export workflow decides before its first release; the default proposal is to prefix such a cell with a quote mark and to tell the person (card in that workflow's CHECKLIST too).
- [ ] Follow upstream: `csv` is pinned exactly; bump in small steps.
- [ ] Mapping of a table to the records of a kind is the job of the module (fs-module-table), not of this package.
