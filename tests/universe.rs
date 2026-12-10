//! Tests for the simulation, using only the public API. They run natively
//! with `cargo test` (no browser needed).

use wasm_game_of_life::{Cell, Pattern, Universe};

fn live_cells(u: &Universe) -> Vec<(u32, u32)> {
    let width = u.width();
    u.get_cells()
        .iter()
        .enumerate()
        .filter(|(_, &cell)| cell == Cell::Alive)
        .map(|(i, _)| (i as u32 / width, i as u32 % width))
        .collect()
}

fn cell_at(u: &Universe, row: u32, col: u32) -> Cell {
    u.get_cells()[(row * u.width() + col) as usize]
}

#[test]
fn spaceship_after_one_tick() {
    let mut u = Universe::with_size(6, 6);
    u.set_cells(&[(1, 2), (2, 3), (3, 1), (3, 2), (3, 3)]);
    u.tick();
    assert_eq!(live_cells(&u), vec![(2, 1), (2, 3), (3, 2), (3, 3), (4, 2)]);
}

#[test]
fn blinker_oscillates_with_period_2() {
    let mut u = Universe::with_size(8, 8);
    u.insert_pattern(Pattern::Blinker, 4, 4);
    let start = live_cells(&u);
    u.tick();
    assert_ne!(live_cells(&u), start);
    u.tick();
    assert_eq!(live_cells(&u), start);
}

#[test]
fn glider_moves_one_cell_diagonally_every_4_ticks() {
    let mut u = Universe::with_size(16, 16);
    u.create_glider(5, 5);
    let start = live_cells(&u);
    u.tick_many(4);
    let moved: Vec<_> = start.iter().map(|&(r, c)| (r + 1, c + 1)).collect();
    assert_eq!(live_cells(&u), moved);
}

#[test]
fn glider_crosses_the_edge() {
    let mut u = Universe::with_size(8, 8);
    u.create_glider(6, 6);
    u.tick_many(4 * 8); // goes all the way round the torus
    let mut v = Universe::with_size(8, 8);
    v.create_glider(6, 6);
    assert_eq!(live_cells(&u), live_cells(&v));
    assert_eq!(u.population(), 5);
}

#[test]
fn pattern_near_the_corner_does_not_panic() {
    let mut u = Universe::with_size(32, 32);
    u.insert_pattern(Pattern::Pulsar, 0, 0);
    assert_eq!(u.population(), 48);
}

#[test]
fn pulsar_has_period_3() {
    let mut u = Universe::with_size(32, 32);
    u.insert_pattern(Pattern::Pulsar, 16, 16);
    let start = live_cells(&u);
    u.tick_many(3);
    assert_eq!(live_cells(&u), start);
}

#[test]
fn lwss_moves_two_cells_every_4_ticks() {
    let mut u = Universe::with_size(32, 32);
    u.insert_pattern(Pattern::Lwss, 16, 16);
    assert_eq!(u.population(), 9);
    let start = live_cells(&u);
    u.tick_many(4);
    let after = live_cells(&u);
    assert_eq!(after.len(), 9);
    let shift_r = after[0].0 as i64 - start[0].0 as i64;
    let shift_c = after[0].1 as i64 - start[0].1 as i64;
    assert_eq!(shift_r.abs() + shift_c.abs(), 2);
}

#[test]
fn gosper_gun_fires_a_glider_every_30_ticks() {
    let mut u = Universe::with_size(100, 100);
    u.insert_pattern(Pattern::GosperGliderGun, 20, 30);
    assert_eq!(u.population(), 36);
    u.tick_many(30);
    assert_eq!(u.population(), 36 + 5);
    u.tick_many(30);
    assert_eq!(u.population(), 36 + 10);
}

#[test]
fn rules_round_trip() {
    let mut u = Universe::with_size(4, 4);
    assert_eq!(u.rules(), "B3/S23");
    u.set_rules("b36/s23").unwrap();
    assert_eq!(u.rules(), "B36/S23");
    u.set_rules("B2/S").unwrap();
    assert_eq!(u.rules(), "B2/S");
    assert!(u.set_rules("B9/S23").is_err());
    assert!(u.set_rules("xyz").is_err());
    // An invalid rule leaves the current one untouched.
    assert_eq!(u.rules(), "B2/S");
}

#[test]
fn highlife_rule_lets_six_neighbours_give_birth() {
    let mut u = Universe::with_size(8, 8);
    u.set_rules("B36/S23").unwrap();
    // A dead cell at (3, 3) with 6 live neighbours.
    u.set_cells(&[(2, 2), (2, 3), (2, 4), (4, 2), (4, 3), (4, 4)]);
    u.tick();
    assert_eq!(cell_at(&u, 3, 3), Cell::Alive);
}

#[test]
fn rle_with_header_and_comments() {
    let mut u = Universe::with_size(8, 8);
    let rle = "#N Glider\nx = 3, y = 3, rule = B3/S23\nbo$2bo$3o!";
    u.insert_rle(rle, 4, 4).unwrap();
    // The 3x3 pattern is centred on (4, 4), so its top-left corner is (3, 3).
    assert_eq!(live_cells(&u), vec![(3, 4), (4, 5), (5, 3), (5, 4), (5, 5)]);
    assert!(u.insert_rle("3o?", 0, 0).is_err());
}

#[test]
fn toggle_and_set_cell() {
    let mut u = Universe::with_size(4, 4);
    u.toggle_cell(1, 2);
    assert_eq!(cell_at(&u, 1, 2), Cell::Alive);
    u.toggle_cell(1, 2);
    assert_eq!(cell_at(&u, 1, 2), Cell::Dead);
    u.set_cell(5, 6, true); // wraps to (1, 2)
    assert_eq!(cell_at(&u, 1, 2), Cell::Alive);
}

#[test]
fn clear_and_invert() {
    let mut u = Universe::with_size(4, 4);
    u.invert();
    assert_eq!(u.population(), 16);
    u.clear();
    assert_eq!(u.population(), 0);
}

#[test]
fn generation_counter() {
    let mut u = Universe::with_size(4, 4);
    u.tick_many(5);
    assert_eq!(u.generation(), 5);
    u.clear();
    assert_eq!(u.generation(), 0);
}
