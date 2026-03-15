use anyhow::{Context, Result};
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};

use super::{transport_mask_to_modes, Config};

impl Config {
    /// Load config from NVS, falling back to compile-time defaults for any missing key.
    pub fn load(partition: EspDefaultNvsPartition) -> Result<Self> {
        let mut cfg = Self::defaults();

        let nvs = EspNvs::<NvsDefault>::new(partition, "config", false)
            .context("Failed to open NVS namespace")?;

        let mut buf = [0u8; 65];
        if let Ok(Some(s)) = nvs.get_str("station_id", &mut buf) {
            cfg.station_id = s.to_string();
        }
        if let Ok(Some(v)) = nvs.get_u16("refresh_secs") {
            cfg.refresh_interval_secs = v as u64;
        }
        if let Ok(Some(v)) = nvs.get_u8("lcd_cols") {
            cfg.lcd_cols = v as usize;
        }
        if let Ok(Some(v)) = nvs.get_u8("lcd_rows") {
            cfg.lcd_rows = v as usize;
        }
        if let Ok(Some(mask)) = nvs.get_u8("transport_mask") {
            cfg.transport_filters = transport_mask_to_modes(mask);
        }

        Ok(cfg)
    }

    /// Persist overridable config fields to NVS.
    pub fn save(&self, partition: EspDefaultNvsPartition) -> Result<()> {
        use super::modes_to_transport_mask;

        let nvs = EspNvs::<NvsDefault>::new(partition, "config", true)
            .context("Failed to open NVS namespace for writing")?;

        nvs.set_str("station_id", &self.station_id)
            .context("Failed to write station_id")?;
        nvs.set_u16("refresh_secs", self.refresh_interval_secs as u16)
            .context("Failed to write refresh_secs")?;
        nvs.set_u8("lcd_cols", self.lcd_cols as u8)
            .context("Failed to write lcd_cols")?;
        nvs.set_u8("lcd_rows", self.lcd_rows as u8)
            .context("Failed to write lcd_rows")?;
        nvs.set_u8("transport_mask", modes_to_transport_mask(&self.transport_filters))
            .context("Failed to write transport_mask")?;

        Ok(())
    }
}
