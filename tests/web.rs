//! Tests that need a browser (they use `Math.random()` from JS).
//! Run with `wasm-pack test --headless --firefox` (or `--chrome`).

#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use wasm_game_of_life::Universe;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn new_universe_is_128x128_and_randomly_filled() {
    let u = Universe::new();
    assert_eq!((u.width(), u.height()), (128, 128));
    let population = u.population();
    // ~50% of 16384 cells; a very loose bound so the test never flakes.
    assert!(population > 4000 && population < 12000);
}

#[wasm_bindgen_test]
fn restart_resets_the_generation() {
    let mut u = Universe::new();
    u.tick_many(3);
    u.restart();
    assert_eq!(u.generation(), 0);
    assert!(u.population() > 0);
}

#[wasm_bindgen_test]
fn spaceship_after_one_tick_in_the_browser() {
    let mut u = Universe::with_size(6, 6);
    u.set_cells(&[(1, 2), (2, 3), (3, 1), (3, 2), (3, 3)]);
    u.tick();

    let mut expected = Universe::with_size(6, 6);
    expected.set_cells(&[(2, 1), (2, 3), (3, 2), (3, 3), (4, 2)]);
    assert_eq!(u.get_cells(), expected.get_cells());
}
