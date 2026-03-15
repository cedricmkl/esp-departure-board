use anyhow::Result;

use crate::formatting::{clean_dest, departure_minutes, smart_truncate};
use crate::transport::Departure;

#[cfg(target_os = "espidf")]
pub mod lcd;

/// Implement this to support different display backends (LCD, OLED, terminal, mock…).
pub trait DepartureDisplay {
    fn show_departures(&mut self, departures: &[Departure], now_minutes: i64) -> Result<()>;
    fn show_error(&mut self, msg: &str) -> Result<()>;
    fn show_status(&mut self, msg: &str) -> Result<()>;
}

/// Format a single LCD line for one departure.
/// Layout: `{label} {dest}{padding}{time}`
/// Example (16 cols): `"T6 Wabern     2m"` or `"T6 Thun Markt 11m"`
pub fn format_departure_line(dep: &Departure, now_minutes: i64, cols: usize) -> String {
    let mins_until = departure_minutes(dep, now_minutes);
    let time_str = if mins_until <= 0 {
        "now".to_string()
    } else {
        format!("{}m", mins_until)
    };

    let label = dep.label();
    // Budget: label + space + dest + space + time = cols
    let available = cols
        .saturating_sub(label.len())
        .saturating_sub(1) // space after label
        .saturating_sub(1) // space before time
        .saturating_sub(time_str.len());
    let dest = smart_truncate(&clean_dest(&dep.to), available);

    let pad = cols
        .saturating_sub(label.len())
        .saturating_sub(1)
        .saturating_sub(dest.len())
        .saturating_sub(time_str.len());

    format!("{} {}{}{}", label, dest, " ".repeat(pad), time_str)
}
