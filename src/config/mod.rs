use crate::transport::TransportMode;

#[cfg(target_os = "espidf")]
pub mod nvs;

pub struct Config {
    /// WiFi SSID — always from env!(), never stored in NVS.
    pub wifi_ssid: &'static str,
    /// WiFi password — always from env!(), never stored in NVS.
    pub wifi_pass: &'static str,
    /// Station ID; overridable via NVS, default from env!().
    pub station_id: String,
    /// Refresh interval in seconds; NVS key "refresh_secs", default 30.
    pub refresh_interval_secs: u64,
    /// LCD column count; NVS key "lcd_cols", default 16.
    pub lcd_cols: usize,
    /// LCD row count; NVS key "lcd_rows", default 2.
    pub lcd_rows: usize,
    /// Transport mode filter; NVS key "transport_mask" (bitmask u8).
    /// Empty = show all modes.
    pub transport_filters: Vec<TransportMode>,
}

impl Config {
    pub fn defaults() -> Self {
        Self {
            wifi_ssid: option_env!("WIFI_SSID").unwrap_or(""),
            wifi_pass: option_env!("WIFI_PASS").unwrap_or(""),
            station_id: option_env!("STATION_ID").unwrap_or("8507000").to_string(),
            refresh_interval_secs: 30,
            lcd_cols: 16,
            lcd_rows: 2,
            transport_filters: vec![],
        }
    }
}

/// Encode a list of transport modes as a u8 bitmask.
/// Bit 0 = Train, 1 = Tram, 2 = Bus, 3 = Ship, 4 = Cableway.
/// 0 means "all modes" (empty filter list).
pub fn modes_to_transport_mask(modes: &[TransportMode]) -> u8 {
    modes.iter().fold(0u8, |acc, m| acc | mode_bit(m))
}

/// Decode a u8 bitmask into transport modes. Returns empty vec for mask == 0 (all modes).
pub fn transport_mask_to_modes(mask: u8) -> Vec<TransportMode> {
    if mask == 0 {
        return vec![];
    }
    [
        TransportMode::Train,
        TransportMode::Tram,
        TransportMode::Bus,
        TransportMode::Ship,
        TransportMode::Cableway,
    ]
    .into_iter()
    .filter(|m| mask & mode_bit(m) != 0)
    .collect()
}

pub fn mode_bit(mode: &TransportMode) -> u8 {
    match mode {
        TransportMode::Train => 0b0000_0001,
        TransportMode::Tram => 0b0000_0010,
        TransportMode::Bus => 0b0000_0100,
        TransportMode::Ship => 0b0000_1000,
        TransportMode::Cableway => 0b0001_0000,
    }
}
