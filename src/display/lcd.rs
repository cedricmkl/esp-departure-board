use anyhow::{anyhow, Result};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::i2c::I2cDriver;
use i2c_character_display::{CharacterDisplayPCF8574T, LcdDisplayType};
use log::{info, warn};

use super::{format_departure_line, DepartureDisplay};
use crate::transport::Departure;

pub struct LcdDisplay<'d> {
    lcd: CharacterDisplayPCF8574T<I2cDriver<'d>, FreeRtos>,
    cols: usize,
    rows: usize,
    initialized: bool,
}

impl<'d> LcdDisplay<'d> {
    pub fn new(
        driver: I2cDriver<'d>,
        display_type: LcdDisplayType,
        cols: usize,
        rows: usize,
    ) -> Self {
        let mut lcd = CharacterDisplayPCF8574T::new(driver, display_type, FreeRtos);
        let initialized = if lcd.init().is_ok() {
            info!("LCD initialized");
            lcd.backlight(true).ok();
            true
        } else {
            warn!("LCD init failed — continuing without display");
            false
        };
        Self { lcd, cols, rows, initialized }
    }
}

impl<'d> DepartureDisplay for LcdDisplay<'d> {
    fn show_departures(&mut self, departures: &[Departure], now_minutes: i64) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }
        self.lcd.clear().map_err(|_| anyhow!("LCD clear failed"))?;
        for (i, dep) in departures.iter().enumerate().take(self.rows) {
            let line = format_departure_line(dep, now_minutes, self.cols);
            self.lcd.set_cursor(0, i as u8).map_err(|_| anyhow!("LCD set_cursor failed"))?;
            let display_line: String = line.chars().take(self.cols).collect();
            self.lcd.print(&display_line).map_err(|_| anyhow!("LCD print failed"))?;
        }
        Ok(())
    }

    fn show_error(&mut self, msg: &str) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }
        self.lcd.clear().map_err(|_| anyhow!("LCD clear failed"))?;
        self.lcd.print(msg).map_err(|_| anyhow!("LCD print failed"))?;
        Ok(())
    }

    fn show_status(&mut self, msg: &str) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }
        self.lcd.clear().map_err(|_| anyhow!("LCD clear failed"))?;
        self.lcd.print(msg).map_err(|_| anyhow!("LCD print failed"))?;
        Ok(())
    }
}
