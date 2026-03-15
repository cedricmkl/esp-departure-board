use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::log::EspLogger;
use esp_idf_svc::sntp::EspSntp;
use esp_timetable::config::Config;
use esp_timetable::display::lcd::LcdDisplay;
use esp_timetable::display::{format_departure_line, DepartureDisplay};
use esp_timetable::formatting::{current_minutes, parse_utc_offset};
use esp_timetable::transport::opendata::OpenDataChProvider;
use esp_timetable::transport::{StationboardQuery, TransportProvider};
use esp_timetable::wifi::WifiManager;
use i2c_character_display::LcdDisplayType;
use log::{error, info};

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();
    EspLogger::initialize_default();

    let peripherals = Peripherals::take().context("Failed to take peripherals")?;
    let sysloop = esp_idf_svc::eventloop::EspSystemEventLoop::take()
        .context("Failed to take system event loop")?;
    let nvs_partition = esp_idf_svc::nvs::EspDefaultNvsPartition::take()
        .context("Failed to take NVS partition")?;

    let config = Config::load(nvs_partition.clone()).unwrap_or_else(|e| {
        log::warn!("NVS load failed ({}), using defaults", e);
        Config::defaults()
    });

    info!(
        "Starting esp-timetable (station {}, {}x{} LCD)",
        config.station_id, config.lcd_cols, config.lcd_rows
    );

    // --- I2C + LCD ---
    let i2c_config = I2cConfig::new().baudrate(Hertz(100_000));
    let i2c_driver = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio21, // SDA
        peripherals.pins.gpio22, // SCL
        &i2c_config,
    )
    .context("Failed to initialize I2C driver")?;

    let mut display = LcdDisplay::new(
        i2c_driver,
        LcdDisplayType::Lcd16x2,
        config.lcd_cols,
        config.lcd_rows,
    );
    display.show_status("Connecting...").ok();

    // --- WiFi ---
    let mut wifi = WifiManager::new(
        peripherals.modem,
        sysloop,
        nvs_partition,
        config.wifi_ssid,
        config.wifi_pass,
    )
    .context("Failed to create WifiManager")?;

    wifi.connect().context("Initial WiFi connect failed")?;

    // --- SNTP ---
    let sntp = EspSntp::new_default().context("Failed to start SNTP")?;
    info!("SNTP started — waiting for time sync...");
    while sntp.get_sync_status() != esp_idf_svc::sntp::SyncStatus::Completed {
        thread::sleep(Duration::from_millis(500));
    }
    info!("SNTP time synced");

    // --- Main loop ---
    let provider = OpenDataChProvider::new();
    let query = StationboardQuery::new(&config.station_id)
        .limit(config.lcd_rows as u8)
        .filters(&config.transport_filters);

    info!("Entering main loop");
    let mut failures: u32 = 0;
    loop {
        wifi.ensure_connected().ok();

        match provider.fetch_stationboard(&query) {
            Ok(departures) => {
                let utc_offset = departures
                    .first()
                    .and_then(|d| d.stop.departure.as_ref())
                    .map(|ts| parse_utc_offset(ts))
                    .unwrap_or(3600);

                let now_mins = current_minutes(utc_offset);
                info!(
                    "Fetched {} departures (UTC offset: {}s)",
                    departures.len(),
                    utc_offset
                );

                for (i, dep) in departures.iter().enumerate().take(config.lcd_rows) {
                    info!("Line {}: [{}]", i, format_departure_line(dep, now_mins, config.lcd_cols));
                }

                display.show_departures(&departures, now_mins).ok();
                failures = 0;
            }
            Err(e) => {
                error!("Fetch failed: {}", e);
                display.show_error("Fetch error").ok();
                failures += 1;
                if failures >= 3 {
                    wifi.ensure_connected().ok();
                    failures = 0;
                }
            }
        }

        thread::sleep(Duration::from_secs(config.refresh_interval_secs));
    }
}
