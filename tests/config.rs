use esp_timetable::config::*;
use esp_timetable::transport::TransportMode;

#[test]
fn defaults_refresh_interval() {
    let cfg = Config::defaults();
    assert_eq!(cfg.refresh_interval_secs, 30);
}

#[test]
fn defaults_lcd_dimensions() {
    let cfg = Config::defaults();
    assert_eq!(cfg.lcd_cols, 16);
    assert_eq!(cfg.lcd_rows, 2);
}

#[test]
fn defaults_no_transport_filters() {
    let cfg = Config::defaults();
    assert!(cfg.transport_filters.is_empty());
}

#[test]
fn transport_mask_roundtrip_empty() {
    let mask = modes_to_transport_mask(&[]);
    assert_eq!(mask, 0);
    assert!(transport_mask_to_modes(mask).is_empty());
}

#[test]
fn transport_mask_roundtrip_single() {
    let modes = vec![TransportMode::Tram];
    let mask = modes_to_transport_mask(&modes);
    let decoded = transport_mask_to_modes(mask);
    assert_eq!(decoded, vec![TransportMode::Tram]);
}

#[test]
fn transport_mask_roundtrip_multiple() {
    let modes = vec![TransportMode::Train, TransportMode::Bus, TransportMode::Ship];
    let mask = modes_to_transport_mask(&modes);
    let decoded = transport_mask_to_modes(mask);
    assert_eq!(decoded.len(), 3);
    assert!(decoded.contains(&TransportMode::Train));
    assert!(decoded.contains(&TransportMode::Bus));
    assert!(decoded.contains(&TransportMode::Ship));
}

#[test]
fn transport_mask_all_modes() {
    let modes = vec![
        TransportMode::Train,
        TransportMode::Tram,
        TransportMode::Bus,
        TransportMode::Ship,
        TransportMode::Cableway,
    ];
    let mask = modes_to_transport_mask(&modes);
    assert_eq!(mask, 0b0001_1111);
    assert_eq!(transport_mask_to_modes(mask).len(), 5);
}
