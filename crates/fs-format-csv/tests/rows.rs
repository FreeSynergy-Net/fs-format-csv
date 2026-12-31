//! Rows of the CSV package: each rule of the reader and the writer on a small text.
//!
//! Pattern: Table of cases – each row names one rule and proves it.

use fs_format_csv::{
    BYTES_MOST, CELL_BYTES_MOST, COLUMNS_MOST, CsvFault, Dialect, Limits, ROWS_MOST, Table,
    read_csv, write_csv,
};

const LIMITS: Limits = Limits {
    bytes: 4096,
    rows: 20,
    columns: 8,
    cell_bytes: 64,
};

fn read(text: &str) -> Result<Table, CsvFault> {
    read_csv(text.as_bytes(), Dialect::Comma, LIMITS)
}

fn word(text: &str) -> &'static str {
    read(text).expect_err(text).word()
}

fn cells(row: &[&str]) -> Vec<String> {
    row.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn a_plain_file_reads_to_a_header_and_rows() {
    let table = read("title,pages\r\nDune,412\r\nEmma,474\r\n").unwrap();
    assert_eq!(table.header(), cells(&["title", "pages"]));
    assert_eq!(
        table.rows(),
        [cells(&["Dune", "412"]), cells(&["Emma", "474"])]
    );
}

#[test]
fn line_feed_endings_and_a_missing_last_newline_read_the_same() {
    let crlf = read("a,b\r\n1,2\r\n").unwrap();
    assert_eq!(read("a,b\n1,2\n").unwrap(), crlf);
    assert_eq!(read("a,b\n1,2").unwrap(), crlf);
}

#[test]
fn quotes_commas_and_line_breaks_inside_a_cell_are_kept() {
    let table = read("a,b\n\"x, \"\"y\"\"\",\"line\nbreak\"\n").unwrap();
    assert_eq!(table.rows()[0], cells(&["x, \"y\"", "line\nbreak"]));
}

#[test]
fn a_byte_order_mark_is_dropped() {
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(b"a,b\n1,2\n");
    let table = read_csv(&bytes, Dialect::Comma, LIMITS).unwrap();
    assert_eq!(table.header(), cells(&["a", "b"]));
}

#[test]
fn a_formula_in_a_cell_stays_text() {
    let table = read("a,b\n=SUM(A1:A3),+1\n").unwrap();
    assert_eq!(table.rows()[0], cells(&["=SUM(A1:A3)", "+1"]));
}

#[test]
fn the_three_dialects_read_and_write_back_to_an_equal_table() {
    for dialect in [Dialect::Comma, Dialect::Semicolon, Dialect::Tab] {
        let table = Table::new(
            cells(&["a", "b"]),
            vec![cells(&["x;y", "p\tq"]), cells(&["1,5", "\"z\""])],
            LIMITS,
        )
        .unwrap();
        let bytes = write_csv(&table, dialect, LIMITS).unwrap();
        assert_eq!(
            read_csv(&bytes, dialect, LIMITS).unwrap(),
            table,
            "{dialect:?}"
        );
    }
}

#[test]
fn the_writer_writes_one_canonical_text() {
    let table = read("a,b\n\"x\",\"y z\"\n").unwrap();
    let first = write_csv(&table, Dialect::Comma, LIMITS).unwrap();
    assert_eq!(first, b"a,b\r\nx,y z\r\n");
    let again = write_csv(
        &read_csv(&first, Dialect::Comma, LIMITS).unwrap(),
        Dialect::Comma,
        LIMITS,
    )
    .unwrap();
    assert_eq!(again, first);
}

#[test]
fn each_refusal_has_its_word() {
    assert_eq!(word(""), "csv-no-header");
    assert_eq!(word("a,,c\n1,2,3\n"), "csv-header-empty");
    assert_eq!(word("a,a\n1,2\n"), "csv-header-twice");
    assert_eq!(word("a,b\n1\n"), "csv-ragged");
    assert_eq!(word("a,b\n1,2,3\n"), "csv-ragged");
    // an unclosed quote runs to the end of the text: the line is then too short, so it is refused as ragged
    assert!(read("a,b\n\"1,2\n").is_err());
    assert_eq!(word("a,b\n1,\0\n"), "csv-nul-character");
    assert_eq!(
        read_csv(b"a,b\n1,\xFF\n", Dialect::Comma, LIMITS)
            .expect_err("bytes")
            .word(),
        "csv-not-utf8"
    );
}

#[test]
fn the_limits_are_told_by_the_caller_and_refuse_early() {
    let long = format!("a\n{}\n", "x".repeat(65));
    assert_eq!(word(&long), "csv-cell-too-long");
    let wide = format!("{}\n{}\n", ["c"; 9].join(","), ["1"; 9].join(","));
    assert_eq!(word(&wide), "csv-too-wide");
    let many = format!("a\n{}", "1\n".repeat(21));
    assert_eq!(word(&many), "csv-too-many-rows");
    let big = vec![b'a'; 4097];
    assert_eq!(
        read_csv(&big, Dialect::Comma, LIMITS)
            .expect_err("size")
            .word(),
        "csv-too-long"
    );
    let tight = Limits { bytes: 8, ..LIMITS };
    let table = read("a,b\n1,2\n").unwrap();
    assert_eq!(
        write_csv(&table, Dialect::Comma, tight)
            .expect_err("write")
            .word(),
        "csv-too-long"
    );
}

#[test]
fn a_table_built_by_hand_is_checked_like_a_read_one() {
    assert_eq!(
        Table::new(vec![], vec![], LIMITS).expect_err("none"),
        CsvFault::NoHeader
    );
    assert_eq!(
        Table::new(cells(&["a"]), vec![cells(&["1", "2"])], LIMITS).expect_err("ragged"),
        CsvFault::Ragged
    );
}

#[test]
fn the_limits_are_ceilings_a_caller_may_only_lower() {
    let huge = Limits {
        bytes: usize::MAX,
        rows: usize::MAX,
        columns: usize::MAX,
        cell_bytes: usize::MAX,
    };
    assert_eq!(huge.clamped(), Limits::CEILING);
    // a cell over the ceiling is refused although the caller asked for no bound
    let cell = "x".repeat(CELL_BYTES_MOST + 1);
    let table = read_csv(format!("a\n{cell}\n").as_bytes(), Dialect::Comma, huge);
    assert_eq!(table.expect_err("ceiling").word(), "csv-cell-too-long");
    // a header wider than the ceiling is refused
    let wide = vec!["c".to_owned(); COLUMNS_MOST + 1]
        .iter()
        .enumerate()
        .map(|(at, c)| format!("{c}{at}"))
        .collect::<Vec<_>>();
    assert_eq!(
        Table::new(wide, vec![], huge).expect_err("wide"),
        CsvFault::TooWide
    );
    assert_eq!(Limits::CEILING.bytes, BYTES_MOST);
    assert_eq!(Limits::CEILING.rows, ROWS_MOST);
}
