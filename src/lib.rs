//! BGrid coordinate system utilities (Rust)

use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub lat: f64,
    pub lon: f64,
    pub bounds: [[f64; 2]; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GridCell {
    pub index: u16,
    pub grid: Vec<u16>,
    pub center: (f64, f64),
    pub bounds: [[f64; 2]; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub enum DisplayMode {
    Numbers,
    Words,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BGridError {
    InvalidLatLon,
    InvalidLevels,
    InvalidGrid,
    InvalidLanguage(String),
    InvalidWords,
    MissingWords,
    Io(String),
    Json(String),
}

impl fmt::Display for BGridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BGridError::InvalidLatLon => write!(f, "lat/lon must be finite numbers"),
            BGridError::InvalidLevels => write!(f, "levels must be a positive integer"),
            BGridError::InvalidGrid => write!(f, "bgridArray must be a non-empty array of valid indices"),
            BGridError::InvalidLanguage(lang) => write!(f, "unsupported language: {lang}"),
            BGridError::InvalidWords => write!(f, "invalid words array (must be 2048 words)"),
            BGridError::MissingWords => write!(f, "words array required for words mode"),
            BGridError::Io(msg) => write!(f, "io error: {msg}"),
            BGridError::Json(msg) => write!(f, "json error: {msg}"),
        }
    }
}

impl std::error::Error for BGridError {}

pub const SUPPORTED_LANGS: [&str; 9] = ["cs", "en", "es", "fr", "it", "ja", "ko", "pt", "zh"];

fn divisors_for_level(level: usize) -> (u16, u16) {
    if level % 2 == 1 { (64, 32) } else { (32, 64) }
}

/// Convert coordinates to BGrid indices (1-based), mirroring bgrid-js.
pub fn coords_to_bgrid(lat: f64, lon: f64, levels: usize) -> Result<Vec<u16>, BGridError> {
    if !lat.is_finite() || !lon.is_finite() {
        return Err(BGridError::InvalidLatLon);
    }
    if levels < 1 {
        return Err(BGridError::InvalidLevels);
    }

    let mut x = (lon + 180.0) / 360.0;
    let mut y = (90.0 - lat) / 180.0; // match JS orientation

    let mut result = Vec::with_capacity(levels);
    for i in 1..=levels {
        let (div_lon, div_lat) = divisors_for_level(i);
        let col = (x * div_lon as f64).floor() as u16;
        let row = (y * div_lat as f64).floor() as u16;
        let index = row * div_lon + col + 1;
        result.push(index);
        x = x * div_lon as f64 - col as f64;
        y = y * div_lat as f64 - row as f64;
    }

    Ok(result)
}

/// Convert BGrid indices to a cell (center + bounds), mirroring bgrid-js.
pub fn bgrid_to_cell(bgrid: &[u16]) -> Result<Cell, BGridError> {
    if bgrid.is_empty() {
        return Err(BGridError::InvalidGrid);
    }

    let mut min_lon = -180.0;
    let mut max_lon = 180.0;
    let mut min_lat = -90.0;
    let mut max_lat = 90.0;

    for (i, &idx1) in bgrid.iter().enumerate() {
        if idx1 < 1 || idx1 > 2048 {
            return Err(BGridError::InvalidGrid);
        }
        let level = i + 1;
        let (div_lon, div_lat) = divisors_for_level(level);
        let idx0 = idx1 - 1;
        let col = idx0 % div_lon;
        let row = idx0 / div_lon;

        let lon_width = (max_lon - min_lon) / div_lon as f64;
        let lat_height = (max_lat - min_lat) / div_lat as f64;

        min_lon = min_lon + col as f64 * lon_width;
        max_lon = min_lon + lon_width;

        let new_max_lat = max_lat - row as f64 * lat_height;
        let new_min_lat = new_max_lat - lat_height;
        min_lat = new_min_lat;
        max_lat = new_max_lat;
    }

    Ok(Cell {
        lat: (min_lat + max_lat) / 2.0,
        lon: (min_lon + max_lon) / 2.0,
        bounds: [[min_lat, min_lon], [max_lat, max_lon]],
    })
}

/// Generate all cells for a given level and parent grid (same as bgrid-js getGridCells).
pub fn get_grid_cells(level: usize, parent_grid: &[u16], max_level: usize) -> Result<Vec<GridCell>, BGridError> {
    if level == 0 || level > max_level {
        return Ok(Vec::new());
    }
    let (div_lon, div_lat) = divisors_for_level(level);
    let total = (div_lon as usize) * (div_lat as usize);

    let mut cells = Vec::with_capacity(total);
    for i in 1..=total {
        let mut grid = parent_grid.to_vec();
        grid.push(i as u16);
        let cell = bgrid_to_cell(&grid)?;
        cells.push(GridCell {
            index: i as u16,
            grid,
            center: (cell.lat, cell.lon),
            bounds: cell.bounds,
        });
    }

    Ok(cells)
}

/// Load a BIP39 wordlist from disk (JSON array of 2048 strings).
pub fn load_language(lang: &str, base_path: &Path) -> Result<Vec<String>, BGridError> {
    if !SUPPORTED_LANGS.contains(&lang) {
        return Err(BGridError::InvalidLanguage(lang.to_string()));
    }
    let filename = format!("bip39-{lang}.json");
    let path = base_path.join(filename);
    let text = fs::read_to_string(&path).map_err(|e| BGridError::Io(e.to_string()))?;
    let words: Vec<String> = serde_json::from_str(&text).map_err(|e| BGridError::Json(e.to_string()))?;
    if words.len() != 2048 {
        return Err(BGridError::InvalidWords);
    }
    Ok(words)
}

/// Convert number (1..2048) to a word. Returns None on invalid input.
pub fn number_to_word<'a>(number: u16, words: &'a [String]) -> Option<&'a str> {
    if words.len() != 2048 || number < 1 || number > 2048 {
        return None;
    }
    words.get((number - 1) as usize).map(|s| s.as_str())
}

/// Convert word to number (1..2048). Case-insensitive to match bgrid-js.
pub fn word_to_number(word: &str, words: &[String]) -> Option<u16> {
    if words.len() != 2048 {
        return None;
    }
    let target = word.to_lowercase();
    words.iter().position(|w| w.to_lowercase() == target).map(|i| (i + 1) as u16)
}

/// Render a grid as numbers or words.
pub fn grid_to_display(grid: &[u16], mode: DisplayMode, words: Option<&[String]>) -> Result<String, BGridError> {
    if grid.is_empty() {
        return Ok(String::new());
    }
    match mode {
        DisplayMode::Numbers => Ok(grid.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")),
        DisplayMode::Words => {
            let words = words.ok_or(BGridError::MissingWords)?;
            if words.len() != 2048 {
                return Err(BGridError::InvalidWords);
            }
            let out = grid
                .iter()
                .map(|n| number_to_word(*n, words).unwrap_or("").to_string())
                .collect::<Vec<_>>()
                .join(",");
            Ok(out)
        }
    }
}
