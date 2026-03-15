use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use log::{info, warn};

pub struct WifiManager<'d> {
    wifi: BlockingWifi<EspWifi<'d>>,
    ssid: String,
    password: String,
}

impl<'d> WifiManager<'d> {
    pub fn new(
        modem: Modem<'d>,
        sysloop: EspSystemEventLoop,
        nvs: EspDefaultNvsPartition,
        ssid: &str,
        password: &str,
    ) -> Result<Self> {
        let esp_wifi = EspWifi::new(modem, sysloop.clone(), Some(nvs))
            .context("Failed to create EspWifi")?;
        let wifi = BlockingWifi::wrap(esp_wifi, sysloop)
            .context("Failed to create BlockingWifi")?;

        Ok(Self {
            wifi,
            ssid: ssid.to_string(),
            password: password.to_string(),
        })
    }

    pub fn connect(&mut self) -> Result<()> {
        self.wifi
            .set_configuration(&Configuration::Client(ClientConfiguration {
                ssid: self.ssid.as_str().try_into().expect("SSID too long"),
                password: self.password.as_str().try_into().expect("Password too long"),
                auth_method: AuthMethod::WPA2Personal,
                ..Default::default()
            }))
            .context("Failed to set WiFi configuration")?;

        self.wifi.start().context("Failed to start WiFi")?;
        self.wifi.connect().context("WiFi connect failed")?;
        self.wifi.wait_netif_up().context("Network interface not up")?;

        let ip = self.wifi.wifi().sta_netif().get_ip_info()?.ip;
        info!("WiFi connected! IP: {}", ip);
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.wifi.is_connected().unwrap_or(false)
    }

    /// Reconnect if not connected, with exponential backoff capped at 60 s.
    pub fn ensure_connected(&mut self) -> Result<()> {
        if self.is_connected() {
            return Ok(());
        }

        let mut delay_secs: u64 = 2;
        loop {
            warn!("WiFi disconnected — reconnecting in {}s...", delay_secs);
            thread::sleep(Duration::from_secs(delay_secs));

            self.wifi.disconnect().ok();
            self.wifi.stop().ok();

            match self.connect() {
                Ok(()) => {
                    info!("WiFi reconnected");
                    return Ok(());
                }
                Err(e) => {
                    warn!("Reconnect failed: {}", e);
                    delay_secs = (delay_secs * 2).min(60);
                }
            }
        }
    }
}
