use mantine::{NumberFormat, format_countdown, highlight_ranges, pagination_range};

#[test]
fn clipping_and_escaping_keep_the_smallest_displayed_time_unit() {
    assert_eq!(format_countdown(3_599_100, "HH:mm:ss"), "01:00:00");
    assert_eq!(format_countdown(3_599_115, "mm[m] ss.SS"), "59m 59.11");
    assert_eq!(format_countdown(86_400_001, "D[d] H[ hours]"), "1d 1 hours");
}

#[test]
fn highlights_are_utf8_offsets_even_when_lowercasing_changes_length() {
    let text = "İstanbul + 東京 東京港";
    let keys = ["i\u{307}", "東京", "東京港", ""].map(str::to_string);
    let matches = highlight_ranges(text, &keys)
        .into_iter()
        .map(|range| &text[range])
        .collect::<Vec<_>>();
    assert_eq!(matches, ["İ", "東京", "東京港"]);
}

#[test]
fn a_localized_number_can_be_edited_and_parsed_after_formatting() {
    let format = NumberFormat {
        decimal_scale: Some(2),
        fixed_decimal_scale: true,
        thousands_separator: Some('.'),
        decimal_separator: ',',
        prefix: "€".into(),
        suffix: " per hour".into(),
        ..Default::default()
    };
    let amount = -12890.5;
    let rendered = format.format(amount);
    assert_eq!(rendered, "-€12.890,50 per hour");
    assert_eq!(format.parse(&rendered), Some(amount));
    assert_eq!(format.parse("12,5"), Some(12.5));
}

#[test]
fn pagination_gaps_stay_outside_the_active_window() {
    for total in 1..40 {
        for page in 1..=total {
            let range = pagination_range(1, total, page, 1, 1);
            assert!(range.contains(&Some(page)));
            assert_eq!(range.first(), Some(&Some(1)));
            assert_eq!(range.last(), Some(&Some(total)));
            assert_eq!(range.len(), total.min(7));
            assert!(range.iter().flatten().is_sorted());
        }
    }
}
