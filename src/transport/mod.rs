use anyhow::Result;
use serde::Deserialize;

pub mod opendata;

// ── Data model ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum TransportMode {
    Train,
    Tram,
    Bus,
    Ship,
    Cableway,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoardType {
    Departure,
    Arrival,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Departure {
    pub category: String,
    pub number: String,
    pub to: String,
    pub operator: Option<String>,
    pub stop: Stop,
}

impl Departure {
    /// Short label for display, e.g. "T6", "B30", "IR36".
    pub fn label(&self) -> String {
        format!("{}{}", self.category, self.number)
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct Stop {
    pub departure: Option<String>,
    pub arrival: Option<String>,
    pub delay: Option<i32>,
    pub platform: Option<String>,
    pub prognosis: Option<Prognosis>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Prognosis {
    pub platform: Option<String>,
    pub arrival: Option<String>,
    pub departure: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Station {
    pub id: Option<String>,
    pub name: Option<String>,
    pub coordinate: Option<Coordinate>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Coordinate {
    pub x: Option<f64>,
    pub y: Option<f64>,
}

// ── Query builder ────────────────────────────────────────────────────────────

pub struct StationboardQuery {
    pub station: String,
    pub limit: u8,
    pub board_type: BoardType,
    pub filters: Vec<TransportMode>,
}

impl StationboardQuery {
    pub fn new(station: impl Into<String>) -> Self {
        Self {
            station: station.into(),
            limit: 2,
            board_type: BoardType::Departure,
            filters: vec![],
        }
    }

    pub fn limit(mut self, n: u8) -> Self {
        self.limit = n;
        self
    }

    pub fn board_type(mut self, t: BoardType) -> Self {
        self.board_type = t;
        self
    }

    pub fn filter(mut self, mode: TransportMode) -> Self {
        self.filters.push(mode);
        self
    }

    pub fn filters(mut self, modes: &[TransportMode]) -> Self {
        self.filters = modes.to_vec();
        self
    }
}

// ── TransportProvider trait ──────────────────────────────────────────────────
// Implement this to support different data sources (opendata.ch, others, mocks).

pub trait TransportProvider {
    fn fetch_stationboard(&self, query: &StationboardQuery) -> Result<Vec<Departure>>;
    fn search_stations(&self, name: &str) -> Result<Vec<Station>>;
}
