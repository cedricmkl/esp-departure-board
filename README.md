# ESP32 Timetable Display

Your own real-time public transport departure board powered by ESP32 and Rust.

Fetches live departures from [transport.opendata.ch](https://transport.opendata.ch) and displays them on a small LCD — like a personal SBB/BVB departure monitor on your desk.

```
T6 Wabern     2m
B30 Bern HB   8m
```

## Features

- **Live departures** — train, tram, bus, ship, and cableway schedules updated every 30 seconds
- **Smart formatting** — destination names are intelligently abbreviated to fit the display
- **Configurable** — station, refresh interval, LCD size, and transport mode filters via NVS flash
- **Auto-reconnect** — recovers gracefully from WiFi drops
- **Time-synced** — uses SNTP so "minutes until departure" is always accurate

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

A Nix flake is included — `nix develop` provides all build dependencies.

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

## Roadmap

- [ ] **German transport data** — support [v6.db.transport.rest](https://v6.db.transport.rest) as an alternative data source for Deutsche Bahn departures
- [ ] **OLED display support** — add support for SSD1306 and other OLED screens alongside the current HD44780 LCD
- [ ] **Web flasher** — a website to flash the firmware directly from the browser (no toolchain needed)
- [ ] **Web configuration interface** — configure WiFi, station, and display settings from a browser served by the ESP32
- [ ] **Advanced styling** — configurable display layouts, custom line formats, and theming
- [ ] **Multi-station support** — cycle through or configure multiple stations (e.g. home stop + work stop)
- [ ] **Delay & disruption alerts** — visual indicators when a departure has significant delay or is cancelled
