use esp_timetable::transport::*;
use esp_timetable::transport::opendata::{stationboard_url, ApiResponse};

// ── StationboardQuery builder ────────────────────────────────────────────────

#[test]
fn query_defaults() {
    let q = StationboardQuery::new("8507000");
    assert_eq!(q.station, "8507000");
    assert_eq!(q.limit, 2);
    assert_eq!(q.board_type, BoardType::Departure);
    assert!(q.filters.is_empty());
}

#[test]
fn query_builder_chaining() {
    let q = StationboardQuery::new("8507000")
        .limit(4)
        .board_type(BoardType::Arrival)
        .filter(TransportMode::Tram);
    assert_eq!(q.limit, 4);
    assert_eq!(q.board_type, BoardType::Arrival);
    assert_eq!(q.filters, vec![TransportMode::Tram]);
}

// ── stationboard_url ────────────────────────────────────────────────────────

#[test]
fn url_contains_station_and_limit() {
    let url = stationboard_url(&StationboardQuery::new("8507000"));
    assert!(url.contains("id=8507000"));
    assert!(url.contains("limit=2"));
    assert!(url.contains("type=departure"));
}

#[test]
fn url_with_filters() {
    let q = StationboardQuery::new("8507000")
        .filter(TransportMode::Tram)
        .filter(TransportMode::Bus);
    let url = stationboard_url(&q);
    assert!(url.contains("transportations[]=tram"));
    assert!(url.contains("transportations[]=bus"));
}

#[test]
fn url_arrival_board() {
    let q = StationboardQuery::new("8507000")
        .board_type(BoardType::Arrival);
    let url = stationboard_url(&q);
    assert!(url.contains("type=arrival"));
}

// ── Departure::label ─────────────────────────────────────────────────────────

fn make_dep(category: &str, number: &str) -> Departure {
    Departure {
        category: category.to_string(),
        number: number.to_string(),
        to: "Somewhere".to_string(),
        operator: None,
        stop: Stop {
            departure: None,
            arrival: None,
            delay: None,
            platform: None,
            prognosis: None,
        },
    }
}

#[test]
fn label_tram() {
    assert_eq!(make_dep("T", "6").label(), "T6");
}

#[test]
fn label_bus() {
    assert_eq!(make_dep("B", "30").label(), "B30");
}

#[test]
fn label_intercity() {
    assert_eq!(make_dep("IR", "36").label(), "IR36");
}

// ── JSON deserialization ─────────────────────────────────────────────────────

#[test]
fn deserialize_full_departure() {
    let json = r#"{
        "stationboard": [{
            "category": "T",
            "number": "6",
            "to": "Wabern, Dorf",
            "operator": "BLS",
            "stop": {
                "departure": "2026-03-15T10:30:00+0100",
                "arrival": null,
                "delay": 2,
                "platform": "A",
                "prognosis": {
                    "platform": null,
                    "departure": "2026-03-15T10:32:00+0100",
                    "arrival": null
                }
            }
        }]
    }"#;
    let resp: ApiResponse = serde_json::from_str(json).unwrap();
    let dep = &resp.stationboard[0];
    assert_eq!(dep.label(), "T6");
    assert_eq!(dep.operator.as_deref(), Some("BLS"));
    assert_eq!(dep.stop.delay, Some(2));
    assert_eq!(dep.stop.platform.as_deref(), Some("A"));
    assert!(dep.stop.prognosis.as_ref().unwrap().departure.is_some());
}

#[test]
fn deserialize_minimal_departure() {
    let json = r#"{
        "stationboard": [{
            "category": "B",
            "number": "30",
            "to": "Bern HB",
            "stop": { "departure": "2026-03-15T10:45:00+0100" }
        }]
    }"#;
    let resp: ApiResponse = serde_json::from_str(json).unwrap();
    let dep = &resp.stationboard[0];
    assert_eq!(dep.label(), "B30");
    assert!(dep.stop.delay.is_none());
    assert!(dep.stop.prognosis.is_none());
}
