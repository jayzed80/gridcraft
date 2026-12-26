//! Print areas and print titles survive sheet names with commas: the areas of a defined name
//! split only at commas outside quoted sheet names.

use std::sync::Arc;

use gridcraft_core::RangeRef;
use gridcraft_model::{Sheet, Workbook};

use crate::read::{parse_print_area, parse_print_titles};

#[test]
fn print_area_survives_a_sheet_name_with_a_comma() {
    let mut wb = Workbook::new();
    let mut sheet = Sheet::new("Sales, 2026");
    sheet.print.print_area = RangeRef::parse("A1:D20");
    sheet.print.title_rows = Some((0, 0));
    sheet.print.title_cols = Some((0, 1));
    wb.sheets = vec![Arc::new(sheet)];
    let (read, _) = crate::read_xlsx(&crate::write_xlsx(&wb).unwrap()).unwrap();
    let pr = &read.sheets[0].print;
    assert_eq!(pr.title_rows, Some((0, 0)), "print title rows");
    assert_eq!(pr.title_cols, Some((0, 1)), "print title columns");
    assert_eq!(pr.print_area, RangeRef::parse("A1:D20"), "print area after save and open");
}

#[test]
fn print_area_reads_a_quoted_name_with_an_escaped_quote_and_a_comma() {
    assert_eq!(parse_print_area("'O''Brien, Jr'!$B$2:$C$9"), RangeRef::parse("B2:C9"));
    assert_eq!(parse_print_area("'Sales, 2026'!$A$1:$D$20"), RangeRef::parse("A1:D20"));
}

#[test]
fn print_area_of_several_ranges_keeps_the_first() {
    assert_eq!(parse_print_area("Data!$A$1:$B$2,Data!$D$4:$E$5"), RangeRef::parse("A1:B2"));
    assert_eq!(parse_print_area("'Q1, Q2'!$A$1:$B$2,'Q1, Q2'!$D$4:$E$5"), RangeRef::parse("A1:B2"));
}

#[test]
fn print_titles_read_rows_and_columns_with_commas_in_the_sheet_name() {
    assert_eq!(parse_print_titles("'Sales, 2026'!$1:$2,'Sales, 2026'!$A:$C"), (Some((0, 1)), Some((0, 2))));
    assert_eq!(parse_print_titles("'O''Brien, Jr'!$A:$B,'O''Brien, Jr'!$3:$3"), (Some((2, 2)), Some((0, 1))));
    assert_eq!(parse_print_titles("Data!$1:$1,Data!$B:$B"), (Some((0, 0)), Some((1, 1))));
}
