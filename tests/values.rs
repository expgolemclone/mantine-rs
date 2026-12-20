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

#[cfg(feature = "dropzone")]
#[test]
fn file_filters_match_mime_classes_and_compound_extensions() {
    use mantine::accepts_file;
    assert!(accepts_file("image/*, .tar.gz", "SOURCES.TAR.GZ", ""));
    assert!(accepts_file("image/*", "icon.png", "image/png"));
    assert!(!accepts_file(
        "image/*",
        "icon.png.exe",
        "application/octet-stream"
    ));
    assert!(!accepts_file("image/*", "icon.png", "image-extra/png"));
}

#[cfg(feature = "nprogress")]
#[test]
fn automatic_progress_slows_without_overshooting() {
    use mantine::interval_progress_value as step;
    assert_eq!(
        [step(0.), step(21.), step(60.), step(99.), step(100.)],
        [10., 25., 62., 100., 100.]
    );
}

#[cfg(feature = "spotlight")]
#[test]
fn spotlight_keeps_group_order_and_prioritizes_labels() {
    use mantine::{SpotlightEntry, default_spotlight_filter};
    let entries = [
        SpotlightEntry {
            label: "A".into(),
            keywords: vec!["write".into()],
            ..Default::default()
        },
        SpotlightEntry {
            label: "Write".into(),
            group: "Tools".into(),
            ..Default::default()
        },
        SpotlightEntry {
            label: "Another".into(),
            description: "writer".into(),
            group: "Tools".into(),
            ..Default::default()
        },
    ];
    let results = default_spotlight_filter(" WrItE ", &entries);
    assert_eq!(
        results
            .into_iter()
            .map(|item| item.label)
            .collect::<Vec<_>>(),
        ["Write", "Another", "A"]
    );
}

#[cfg(feature = "emoji")]
#[test]
fn emoji_adapters_normalize_tones_and_search_duplicate_categories() {
    use mantine::{emoji_mart_adapter, emojibase_adapter, search_emojis};
    use serde_json::json;
    let mart = emoji_mart_adapter(&json!({
        "emojis":{"wave":{"name":"Waving hand","keywords":["hello"],"skins":[{"native":"👋"},{"native":"👋🏻"},{"native":"👋🏼"},{"native":"👋🏽"},{"native":"👋🏾"},{"native":"👋🏿"}]}},
        "categories":[{"id":"frequent","emojis":["wave"]},{"id":"people","emojis":["wave"]}]
    }));
    let found = search_emojis(&mart, "Hel");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].toned(4).emoji, "👋🏾");
    let base = emojibase_adapter(
        &json!([{"hexcode":"A","label":"Dog","emoji":"🐕","group":3,"order":1},
      {"hexcode":"B","label":"Cat","emoji":"🐈","group":3,"order":0}]),
    );
    assert_eq!(base.categories[0].emojis, ["B", "A"]);
}

#[cfg(feature = "lightbox")]
#[test]
fn gallery_clamps_replacements_and_only_wraps_when_looping() {
    use leptos::prelude::*;
    use mantine::{LightboxItem, create_lightbox};
    Owner::new().with(|| {
        let g = create_lightbox();
        g.open(vec![LightboxItem::default(); 3], usize::MAX);
        g.next();
        assert_eq!(g.current_index.get_untracked(), 2);
        g.looping.set(true);
        g.next();
        assert_eq!(g.current_index.get_untracked(), 0);
        g.previous();
        assert_eq!(g.current_index.get_untracked(), 2);
        g.open(Vec::new(), 2);
        g.previous();
        assert_eq!(g.current_index.get_untracked(), 0);
    });
}

#[cfg(feature = "code-highlight")]
#[test]
fn code_preserves_indentation_and_distinguishes_nested_keys() {
    use mantine::{normalize_code, serialize_json_viewer_path, strip_shiki_code_blocks};
    let example = "\r\n   \r\n  first\n    second  \n";
    assert_eq!(normalize_code(example, false), "first\n    second");
    assert_eq!(normalize_code(example, true), "  first\n    second");
    assert_ne!(
        serialize_json_viewer_path(&["a.b"]),
        serialize_json_viewer_path(&["a", "b"])
    );
    assert_eq!(
        strip_shiki_code_blocks("<pre class='x'><code><span>&lt;img&gt;</span></code></pre>"),
        "<span>&lt;img&gt;</span>"
    );
}
#[cfg(feature = "syntect")]
#[test]
fn rust_highlighter_retains_source_and_distinguishes_syntax() {
    use leptos::prelude::*;
    use mantine::{ColorScheme, HighlightRequest, create_syntect_adapter};
    Owner::new().with(|| {
        let src = "let number = 42;\nprintln!(\"<p>\");";
        let output = untrack(|| {
            create_syntect_adapter().highlight(HighlightRequest {
                code: src.into(),
                language: "rs".into(),
                color_scheme: ColorScheme::Dark,
            })
        })
        .unwrap();
        assert_eq!(
            output
                .tokens
                .iter()
                .map(|t| t.text.as_str())
                .collect::<String>(),
            src
        );
        assert!(output.tokens.windows(2).any(|w| w[0].style != w[1].style));
    });
}

#[cfg(feature = "dates")]
#[test]
fn leap_weeks_and_quarters_span_calendar_boundaries() {
    use mantine::{
        date, format_date, get_end_of_week, get_month_days, get_quarter_start, get_start_of_week,
        parse_date, shift_month, week_number,
    };
    let feb = date(2024, 2, 29);
    let rows = get_month_days(feb, 1, false);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows.first().unwrap()[0], date(2024, 1, 29));
    assert_eq!(rows.last().unwrap()[6], date(2024, 3, 3));
    assert_eq!(get_month_days(date(2021, 2, 1), 1, false).len(), 4);
    assert_eq!(get_month_days(date(2021, 2, 1), 1, true).len(), 6);
    assert_eq!(get_start_of_week(date(2025, 1, 1), 0), date(2024, 12, 29));
    assert_eq!(get_end_of_week(date(2025, 1, 1), 1), date(2025, 1, 5));
    assert_eq!(
        week_number(&get_month_days(date(2025, 1, 1), 0, false)[0]),
        1
    );
    assert_eq!(get_quarter_start(feb), date(2024, 1, 1));
    assert_eq!(shift_month(feb, 12), date(2025, 2, 28));
    assert_eq!(
        format_date(feb, "[Q]Q DD MMMM YYYY", "en"),
        "Q1 29 February 2024"
    );
    for pattern in ["MM/DD/YYYY", "MMMM D, YYYY", "DD.MM.YYYY", "YYYY年M月D日"] {
        assert_eq!(
            parse_date(&format_date(feb, pattern, "en"), pattern, "en"),
            Some(feb)
        );
    }
    assert!(parse_date("February 29, 2023", "MMMM D, YYYY", "en").is_none());
    let dt = feb.and_hms_opt(19, 31, 23).unwrap();
    for pattern in [
        "DD/MM/YYYY HH:mm:ss",
        "MMMM D, YYYY h:mm:ss A",
        "YYYY-MM-DD[T]HH:mm:ss",
    ] {
        assert_eq!(
            mantine::parse_date_time(&mantine::format_date_time(dt, pattern, "en"), pattern, "en"),
            Some(dt)
        );
    }
    assert!(mantine::parse_date_time("2024-03-01T25:30:00", "YYYY-MM-DD", "en").is_none());
}
#[cfg(feature = "dates")]
#[test]
fn date_selection_and_time_intervals() {
    use mantine::{DatePickerType, DateValue, date, format_time, get_time_range, parse_time};
    let a = date(2024, 3, 4);
    let b = date(2024, 3, 17);
    let mut v = DateValue::empty(DatePickerType::Range);
    v.select(b, false, false);
    v.select(a, false, false);
    assert_eq!(v, DateValue::Range(Some(a), Some(b)));
    v.select(a, false, false);
    v.select(a, false, false);
    assert!(v.is_empty());
    v.select(b, false, true);
    v.select(b, false, true);
    assert_eq!(v, DateValue::Range(Some(b), Some(b)));
    let mut m = DateValue::Multiple(vec![a, b]);
    m.select(b, false, false);
    assert_eq!(m, DateValue::Multiple(vec![a]));
    assert_eq!(
        get_time_range("11:59:10", "12:00:00", "00:00:25"),
        ["11:59:10", "11:59:35", "12:00:00"]
    );
    assert!(get_time_range("08:00", "09:00", "00:00").is_empty());
    assert_eq!(
        format_time(parse_time("00:03").unwrap(), true, false, "am", "pm"),
        "12:03 am"
    );
    assert_eq!(
        format_time(parse_time("12:03").unwrap(), true, true, "am", "pm"),
        "12:03:00 pm"
    );
}
