use std::path::Path;

use bgrid::{bgrid_to_cell, coords_to_bgrid, load_language, DisplayMode, grid_to_display};
use pretty_assertions::assert_eq;

#[test]
fn vectors_match_js() {
    let grid = coords_to_bgrid(40.7128, -74.0060, 3).unwrap();
    assert_eq!(grid, vec![531, 1563, 1600]);
    let cell = bgrid_to_cell(&grid).unwrap();
    assert!((cell.lat - 40.713958740234375).abs() < 1e-6);
    assert!((cell.lon - -74.00527954101562).abs() < 1e-6);

    let grid = coords_to_bgrid(0.0, 0.0, 2).unwrap();
    assert_eq!(grid, vec![1057, 1]);
    let cell = bgrid_to_cell(&grid).unwrap();
    assert!((cell.lat - -0.0439453125).abs() < 1e-6);
    assert!((cell.lon - 0.087890625).abs() < 1e-6);

    let grid = coords_to_bgrid(-33.8688, 151.2093, 4).unwrap();
    assert_eq!(grid, vec![1467, 61, 718, 533]);
    let cell = bgrid_to_cell(&grid).unwrap();
    assert!((cell.lat - -33.86881113052368).abs() < 1e-6);
    assert!((cell.lon - 151.20934009552002).abs() < 1e-6);
}

#[test]
fn load_language_from_json() {
    let words = load_language("en", Path::new("bip39-wordlist")).unwrap();
    assert_eq!(words.len(), 2048);
    let grid = coords_to_bgrid(40.7128, -74.0060, 2).unwrap();
    let display = grid_to_display(&grid, DisplayMode::Words, Some(&words)).unwrap();
    assert!(display.contains(','));
}
