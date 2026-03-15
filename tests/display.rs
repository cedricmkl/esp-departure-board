use esp_timetable::display::format_departure_line;
use esp_timetable::transport::{Departure, Stop};

fn make_dep(category: &str, number: &str, to: &str, departure: Option<&str>) -> Departure {
    Departure {
        category: category.to_string(),
        number: number.to_string(),
        to: to.to_string(),
        operator: None,
        stop: Stop {
            departure: departure.map(str::to_string),
            arrival: None,
            delay: None,
            platform: None,
            prognosis: None,
        },
    }
}

#[test]
fn format_line_exact_16_chars() {
    let dep = make_dep("T", "6", "Wabern", Some("2026-03-15T10:30:00+0100"));
    let line = format_departure_line(&dep, 10 * 60 + 28, 16);
    assert_eq!(line.len(), 16, "expected 16 chars, got: {line:?}");
}

#[test]
fn format_line_shows_now() {
    let dep = make_dep("T", "6", "Wabern", Some("2026-03-15T10:30:00+0100"));
    let line = format_departure_line(&dep, 10 * 60 + 32, 16);
    assert!(line.ends_with("now"), "expected 'now' suffix: {line:?}");
    assert_eq!(line.len(), 16, "expected 16 chars, got: {line:?}");
}

#[test]
fn format_line_20_cols() {
    let dep = make_dep("IR", "36", "Luzern Bahnhofplatz", Some("2026-03-15T10:45:00+0100"));
    let line = format_departure_line(&dep, 10 * 60 + 40, 20);
    assert_eq!(line.len(), 20, "expected 20 chars, got: {line:?}");
}

#[test]
fn format_line_starts_with_label() {
    let dep = make_dep("B", "30", "Bern HB", Some("2026-03-15T10:35:00+0100"));
    let line = format_departure_line(&dep, 10 * 60 + 30, 16);
    assert!(line.starts_with("B30 "), "expected label prefix: {line:?}");
}

#[test]
fn format_line_long_dest_truncated() {
    let dep = make_dep("T", "8", "Thun Bahnhofstrasse", Some("2026-03-15T10:33:00+0100"));
    let line = format_departure_line(&dep, 10 * 60 + 30, 16);
    assert_eq!(line.len(), 16, "expected 16 chars, got: {line:?}");
}
