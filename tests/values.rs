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

#[test]
fn color_conversions_keep_alpha_and_normalize_hue() {
    use mantine::parse_color;
    for hex in [
        "#12345678",
        "#00000000",
        "#ff0000ff",
        "#808080cc",
        "#228be67f",
        "#abcdefff",
    ] {
        assert_eq!(parse_color(hex).unwrap().format("hexa"), hex);
    }
    assert_eq!(
        parse_color("hsla(-0.5turn 100% 50% / 25%)")
            .unwrap()
            .format("rgba"),
        "rgba(0, 255, 255, 0.25)"
    );
    assert_eq!(parse_color("#f0f8").unwrap().format("hexa"), "#ff00ff88");
    assert_eq!(
        parse_color("rgb(100% 0% 0%)").unwrap().format("hsl"),
        "hsl(0, 100%, 50%)"
    );
    for invalid in [
        "#xyz",
        "#aabbcczz",
        "rgb(NaN,0,0)",
        "rgba(300 0 0 / 5)",
        "#🦊ff",
    ] {
        assert!(parse_color(invalid).is_none());
    }
}

#[test]
fn masked_optional_digits_and_shared_dial_codes() {
    use mantine::{COUNTRIES, InputMask, guess_country};
    let zip = InputMask::new("99999?-9999");
    assert!(!zip.apply("1234", None).complete);
    assert_eq!(zip.apply("123a456789", None).text, "12345-6789");
    assert!(zip.apply("12345", None).complete);
    assert_eq!(
        InputMask::new("AA-99").apply("AB1", Some('_')).text,
        "AB-1_"
    );
    assert_eq!(
        guess_country("+1 (416) 123-4567", COUNTRIES).unwrap().iso2,
        "ca"
    );
    assert_eq!(
        guess_country("+1 415 987 0000", COUNTRIES).unwrap().iso2,
        "us"
    );
    assert_eq!(
        guess_country("+81 90 1234 5678", COUNTRIES)
            .unwrap()
            .format_number("9012345678", true),
        "+81 90 1234 5678"
    );
}

#[test]
fn editing_text_after_a_mention_keeps_its_id_and_utf8_boundaries() {
    use mantine::{MentionPattern, MentionText};
    let sources = [MentionPattern::default(), MentionPattern::new("#")];
    let parsed = MentionText::parse("🙂 @[太郎](42) at #[東京](japan)", &sources);
    assert_eq!(parsed.text, "🙂 太郎 at 東京");
    assert_eq!(parsed.mentions[1].id, "japan");
    assert_eq!(
        parsed.apply_change("🙂 太郎 now at 東京"),
        "🙂 @[太郎](42) now at #[東京](japan)"
    );
    assert_eq!(parsed.apply_change("🙂 太郎 at 東"), "🙂 @[太郎](42) at ");
    let mut source = MentionPattern::new("@");
    source.markup = "<__id__|__display__>".into();
    assert_eq!(MentionText::parse("<4|Bob>", &[source]).text, "Bob");
}

#[test]
fn mention_templates_with_one_field_and_overlapping_triggers() {
    use mantine::{MentionPattern, MentionText};
    let mut pattern = MentionPattern::new("@");
    pattern.markup = "<@__id__>".into();
    pattern.with_trigger = true;
    let sources = [pattern];
    let parsed = MentionText::parse("🌿 <@42>! <@7>", &sources);
    assert_eq!(parsed.text, "🌿 @42! @7");
    assert_eq!(parsed.id_text(&sources), "🌿 @42! @7");
    assert_eq!(parsed.apply_change("🌿 @4! @7"), "🌿 ! <@7>");
}
