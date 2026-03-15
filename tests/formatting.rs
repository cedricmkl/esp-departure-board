use esp_timetable::formatting::*;
use esp_timetable::transport::{Departure, Stop};

fn dep(departure: Option<&str>, delay: Option<i32>) -> Departure {
    Departure {
        category: "T".to_string(),
        number: "6".to_string(),
        to: "Wabern".to_string(),
        operator: None,
        stop: Stop {
            departure: departure.map(str::to_string),
            arrival: None,
            delay,
            platform: None,
            prognosis: None,
        },
    }
}

// ── clean_dest ───────────────────────────────────────────────────────────────

#[test]
fn clean_dest_removes_punctuation() {
    assert_eq!(clean_dest("Wabern, Dorf"), "Wabern Dorf");
}

#[test]
fn clean_dest_removes_parentheses() {
    // Only alphanumeric chars remain; accented letters vary by locale, just check no parens
    // ü is stripped (non-ASCII), parens and dot are stripped
    let result = clean_dest("Bern HB (südl.)");
    assert_eq!(result, "Bern HB sdl");
    assert!(!result.contains('(') && !result.contains(')'));
}

#[test]
fn clean_dest_collapses_whitespace() {
    assert_eq!(clean_dest("Foo   Bar"), "Foo Bar");
}

#[test]
fn clean_dest_empty() {
    assert_eq!(clean_dest(""), "");
}

// ── smart_truncate ───────────────────────────────────────────────────────────

#[test]
fn smart_truncate_fits_unchanged() {
    assert_eq!(smart_truncate("Wabern", 16), "Wabern");
}

#[test]
fn smart_truncate_exact_fit() {
    assert_eq!(smart_truncate("Wabern", 9), "Wabern");
}

#[test]
fn smart_truncate_single_word() {
    assert_eq!(smart_truncate("Wabern", 5), "Waber");
}

#[test]
fn smart_truncate_drops_trailing_word() {
    let result = smart_truncate("Thun Markt Rathaus", 10);
    assert!(result.len() <= 10, "got: {result:?}");
}

#[test]
fn smart_truncate_two_words_abbreviated() {
    let result = smart_truncate("Thun Markt", 10);
    assert!(result.len() <= 10, "got: {result:?}");
    assert!(result.contains(' '), "should keep two words: {result:?}");
}

#[test]
fn smart_truncate_empty() {
    assert_eq!(smart_truncate("", 5), "");
}

// ── parse_utc_offset ─────────────────────────────────────────────────────────

#[test]
fn parse_utc_offset_cet() {
    assert_eq!(parse_utc_offset("2026-03-15T00:37:00+0100"), 3600);
}

#[test]
fn parse_utc_offset_cest() {
    assert_eq!(parse_utc_offset("2026-06-15T12:00:00+0200"), 7200);
}

#[test]
fn parse_utc_offset_negative() {
    assert_eq!(parse_utc_offset("2026-01-01T10:00:00-0500"), -18000);
}

#[test]
fn parse_utc_offset_colon_format() {
    assert_eq!(parse_utc_offset("2026-03-15T00:37:00+01:00"), 3600);
}

#[test]
fn parse_utc_offset_missing_defaults_to_cet() {
    assert_eq!(parse_utc_offset("2026-03-15T00:37:00"), 3600);
}

// ── departure_minutes ────────────────────────────────────────────────────────

#[test]
fn departure_minutes_simple() {
    let d = dep(Some("2026-03-15T10:30:00+0100"), None);
    assert_eq!(departure_minutes(&d, 10 * 60 + 28), 2);
}

#[test]
fn departure_minutes_with_delay() {
    // Scheduled 10:30 + 3 min delay = 10:33; now = 10:30 → 3 mins
    let d = dep(Some("2026-03-15T10:30:00+0100"), Some(3));
    assert_eq!(departure_minutes(&d, 10 * 60 + 30), 3);
}

#[test]
fn departure_minutes_past_is_negative() {
    let d = dep(Some("2026-03-15T10:30:00+0100"), None);
    assert_eq!(departure_minutes(&d, 10 * 60 + 35), -5);
}

#[test]
fn departure_minutes_midnight_wraparound() {
    // dep at 00:05, now at 23:55 → should be +10, not -1430
    let d = dep(Some("2026-03-16T00:05:00+0100"), None);
    assert_eq!(departure_minutes(&d, 23 * 60 + 55), 10);
}

#[test]
fn departure_minutes_no_timestamp() {
    let d = dep(None, None);
    assert_eq!(departure_minutes(&d, 600), 0);
}
