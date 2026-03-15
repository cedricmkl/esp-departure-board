# ESP32 Timetable Display

Rust firmware for an ESP32 that fetches live departures from [transport.opendata.ch](https://transport.opendata.ch) and shows them on an I2C LCD. Built with `esp-idf-svc` (std approach).

### Transport

The `TransportProvider` trait abstracts the data source:

```rust
pub trait TransportProvider {
    fn fetch_stationboard(&self, query: &StationboardQuery) -> Result<Vec<Departure>>;
    fn search_stations(&self, name: &str) -> Result<Vec<Station>>;
}
```

**Implementations:**
- `OpenDataChProvider` — fetches live data from the Swiss public transport API via HTTP

### Display

The `DepartureDisplay` trait abstracts the output:

```rust
pub trait DepartureDisplay {
    fn show_departures(&mut self, departures: &[Departure], now_minutes: i64) -> Result<()>;
    fn show_error(&mut self, msg: &str) -> Result<()>;
    fn show_status(&mut self, msg: &str) -> Result<()>;
}
```

**Implementations:**
- `LcdDisplay` — 16x2 or 20x4 HD44780 LCD via I2C (PCF8574T backpack)

LCD output example (16 cols):
```
T6 Wabern     2m
B30 Bern HB   8m
```

## Hardware

- ESP32 DevKit v1 (ESP-WROOM-32)
- 16x2 LCD with PCF8574 I2C backpack
- 4x jumper wires, USB micro-B cable

```
ESP32          LCD I2C Module
─────          ──────────────
VIN (5V)  ──→  VCC
GND       ──→  GND
GPIO21    ──→  SDA
GPIO22    ──→  SCL
```

## Setup

### Toolchain

```bash
cargo install espup ldproxy espflash
espup install
. $HOME/export-esp.sh   # add to shell profile
```

### Configuration

```bash
cp .cargo/config.toml.example .cargo/config.toml
```

Edit `.cargo/config.toml`:

```toml
[env]
WIFI_SSID = "MyNetwork"
WIFI_PASS = "MyPassword"
STATION_ID = "8507000"        # from transport.opendata.ch
```

### Build & Flash

```bash
cargo run                     # build, flash, open serial monitor
```

### Testing

Tests run on the host (x86) — no ESP hardware needed:

```bash
cargo test-host               # alias defined in .cargo/config.toml
```

## Troubleshooting

- **Blank LCD**: Use 5V (`VIN`), adjust the contrast potentiometer on the I2C module
- **Wrong I2C address**: Some modules use `0x3F` instead of `0x27` — scan with a loop over `0x03..=0x77`
- **Permission denied on `/dev/ttyUSB0`**: `sudo usermod -a -G dialout $USER`, then re-login
