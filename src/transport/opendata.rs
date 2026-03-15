use serde::Deserialize;

use super::{BoardType, Departure, StationboardQuery, TransportMode};

// ── OpenData.ch API types ───────────────────────────────────────────────────

#[derive(Debug, Deserialize, Clone)]
pub struct ApiResponse {
    pub stationboard: Vec<Departure>,
}

/// Build the opendata.ch stationboard API URL from a query.
pub fn stationboard_url(query: &StationboardQuery) -> String {
    let board = match query.board_type {
        BoardType::Departure => "departure",
        BoardType::Arrival => "arrival",
    };

    let mut url = format!(
        "http://transport.opendata.ch/v1/stationboard?id={}&limit={}&type={}&fields[]=stationboard",
        query.station, query.limit, board
    );

    for mode in &query.filters {
        let t = match mode {
            TransportMode::Train => "train",
            TransportMode::Tram => "tram",
            TransportMode::Bus => "bus",
            TransportMode::Ship => "ship",
            TransportMode::Cableway => "cableway",
        };
        url.push_str("&transportations[]=");
        url.push_str(t);
    }

    url
}

// ── ESP HTTP provider ───────────────────────────────────────────────────────

#[cfg(target_os = "espidf")]
use anyhow::{bail, Context, Result};
#[cfg(target_os = "espidf")]
use esp_idf_svc::http::client::{Configuration as HttpConfig, EspHttpConnection};
#[cfg(target_os = "espidf")]
use log::info;

#[cfg(target_os = "espidf")]
use super::{Station, TransportProvider};

#[cfg(target_os = "espidf")]
pub struct OpenDataChProvider {
    buffer_size: usize,
}

#[cfg(target_os = "espidf")]
impl OpenDataChProvider {
    pub fn new() -> Self {
        Self { buffer_size: 4096 }
    }

    fn http_get(&self, url: &str) -> Result<Vec<u8>> {
        let config = HttpConfig {
            buffer_size: Some(self.buffer_size),
            buffer_size_tx: Some(1024),
            ..Default::default()
        };
        let mut conn = EspHttpConnection::new(&config)?;
        conn.initiate_request(esp_idf_svc::http::Method::Get, url, &[])?;
        conn.initiate_response()?;

        let status = conn.status();
        if !(200..300).contains(&status) {
            bail!("HTTP {}", status);
        }

        let mut body = Vec::new();
        let mut buf = [0u8; 1024];
        loop {
            let n = conn.read(&mut buf)?;
            if n == 0 {
                break;
            }
            body.extend_from_slice(&buf[..n]);
        }
        Ok(body)
    }
}

#[cfg(target_os = "espidf")]
impl TransportProvider for OpenDataChProvider {
    fn fetch_stationboard(&self, query: &StationboardQuery) -> Result<Vec<Departure>> {
        let url = stationboard_url(query);
        info!("Fetching: {}", url);
        let body = self.http_get(&url)?;
        let parsed: ApiResponse =
            serde_json::from_slice(&body).context("Failed to parse stationboard JSON")?;
        Ok(parsed.stationboard)
    }

    fn search_stations(&self, name: &str) -> Result<Vec<Station>> {
        let url = format!("http://transport.opendata.ch/v1/locations?query={}", name);
        let body = self.http_get(&url)?;
        #[derive(Deserialize)]
        struct LocationsResponse {
            stations: Vec<Station>,
        }
        let parsed: LocationsResponse =
            serde_json::from_slice(&body).context("Failed to parse locations JSON")?;
        Ok(parsed.stations)
    }
}
