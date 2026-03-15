# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

ESP32 firmware in Rust (std, not no_std) that fetches Swiss public transport departures from [transport.opendata.ch](https://transport.opendata.ch) and displays them on an I2C LCD. Uses `esp-idf-svc` bindings to ESP-IDF v5.3.2.

## Build & Run Commands

```bash
cargo run                  # build for ESP32, flash, open serial monitor
cargo build                # build only (xtensa-esp32-espidf target)
cargo test-host            # run tests on host (x86) — alias in .cargo/config.toml
cargo test-host -- <name>  # run a single test by name
```

The default cargo target is `xtensa-esp32-espidf` (set in `.cargo/config.toml`). The `test-host` alias runs `cargo test --no-default-features --target x86_64-unknown-linux-gnu`, which disables the `esp` feature and skips the binary target.

## Environment Setup

- **Nix**: `nix develop` (or direnv) provides build deps. Requires `nix-ld` on NixOS for ESP-IDF pre-built binaries (see `flake.nix` nixosModule).
- **Non-Nix**: `espup install` + `. $HOME/export-esp.sh` for the Xtensa Rust toolchain.
- **Config**: Copy `.cargo/config.toml.example` to `.cargo/config.toml` and fill in `WIFI_SSID`, `WIFI_PASS`, `STATION_ID`. These are compile-time `env!()` / `option_env!()` values.

## Architecture

### Dual-target design

Code compiles for both ESP32 (`xtensa-esp32-espidf`) and host (`x86_64`). ESP-only modules are gated with `#[cfg(target_os = "espidf")]`:
- `src/wifi.rs` — WiFi management (ESP only)
- `src/display/lcd.rs` — HD44780 LCD driver (ESP only)
- `src/config/nvs.rs` — NVS flash storage (ESP only)
- `src/main.rs` — binary entry point (requires `esp` feature)

Host-compatible modules (testable without hardware):
- `src/transport/` — data model + `TransportProvider` trait
- `src/display/mod.rs` — `DepartureDisplay` trait + `format_departure_line()`
- `src/formatting.rs` — text truncation, time parsing, LCD string formatting
- `src/config/mod.rs` — `Config` struct, transport mode bitmask encoding

### Key traits

- **`TransportProvider`** (`transport/mod.rs`) — data source abstraction. Implemented by `OpenDataChProvider`.
- **`DepartureDisplay`** (`display/mod.rs`) — output abstraction. Implemented by `LcdDisplay`.

### Config layering

`Config::defaults()` reads from compile-time env vars. On ESP32, `Config::load()` overlays values from NVS flash (station_id, refresh interval, LCD dimensions, transport filter bitmask).

### LCD formatting pipeline

`Departure` → `format_departure_line()` → `clean_dest()` (strip non-ASCII) → `smart_truncate()` (proportional word abbreviation to fit column width) → padded line string.

## Testing

Tests are integration tests in `tests/` that exercise host-compatible library code. Uses `mockall` for mock traits. Always run with `cargo test-host` — running bare `cargo test` will try to cross-compile tests for ESP32.
