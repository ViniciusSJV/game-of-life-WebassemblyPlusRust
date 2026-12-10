mod utils;

use std::fmt;
use wasm_bindgen::prelude::*;
use web_sys::console;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

const DEFAULT_SIZE: u32 = 128;
const DEFAULT_DENSITY: f64 = 0.5;

/// Measures how long its scope takes, using `console.time` / `console.timeEnd`.
/// Does nothing when profiling is off, so it costs nothing in normal use.
struct Timer<'a> {
    name: &'a str,
    enabled: bool,
}

impl<'a> Timer<'a> {
    fn new(name: &'a str, enabled: bool) -> Timer<'a> {
        if enabled {
            console::time_with_label(name);
        }
        Timer { name, enabled }
    }
}

impl Drop for Timer<'_> {
    fn drop(&mut self) {
        if self.enabled {
            console::time_end_with_label(self.name);
        }
    }
}

#[wasm_bindgen]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Dead = 0,
    Alive = 1,
}

impl Cell {
    fn toggle(&mut self) {
        *self = match *self {
            Cell::Dead => Cell::Alive,
            Cell::Alive => Cell::Dead,
        };
    }
}

/// Classic patterns that can be inserted with `Universe::insert_pattern`.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Period-2 oscillator (3 cells in a row).
    Blinker,
    /// The smallest spaceship; moves diagonally every 4 generations.
    Glider,
    /// Lightweight spaceship; moves horizontally every 4 generations.
    Lwss,
    /// Period-3 oscillator, 13x13.
    Pulsar,
    /// Gosper glider gun: fires a new glider every 30 generations.
    GosperGliderGun,
}

impl Pattern {
    fn rle(self) -> &'static str {
        match self {
            Pattern::Blinker => "3o!",
            Pattern::Glider => "bo$2bo$3o!",
            Pattern::Lwss => "bo2bo$o4b$o3bo$4o!",
            Pattern::Pulsar => {
                "2b3o3b3o2b2$\
                 o4bobo4bo$o4bobo4bo$o4bobo4bo$\
                 2b3o3b3o2b2$\
                 2b3o3b3o2b$\
                 o4bobo4bo$o4bobo4bo$o4bobo4bo2$\
                 2b3o3b3o!"
            }
            Pattern::GosperGliderGun => {
                "24bo$22bobo$12b2o6b2o12b2o$11bo3bo4b2o12b2o$\
                 2o8bo5bo3b2o$2o8bo3bob2o4bobo$10bo5bo7bo$\
                 11bo3bo$12b2o!"
            }
        }
    }
}

/// Live cells as (row, col), plus height and width.
type ParsedRle = (Vec<(i64, i64)>, i64, i64);

/// Parses a pattern in RLE format (the standard format used by LifeWiki and
/// Golly). Returns the live cells as (row, col) relative to the top-left
/// corner, plus the pattern's height and width.
fn parse_rle(rle: &str) -> Result<ParsedRle, String> {
    let mut cells = Vec::new();
    let (mut row, mut col) = (0i64, 0i64);
    let (mut max_row, mut max_col) = (0i64, 0i64);
    let mut count: Option<i64> = None;

    for line in rle.lines() {
        let line = line.trim();
        // Comments (#) and the header line (x = .., y = .., rule = ..).
        if line.starts_with('#') || line.starts_with('x') {
            continue;
        }
        for ch in line.chars() {
            match ch {
                '0'..='9' => {
                    let digit = ch.to_digit(10).unwrap() as i64;
                    count = Some(count.unwrap_or(0) * 10 + digit);
                }
                'b' | '.' => {
                    col += count.take().unwrap_or(1);
                }
                'o' | 'A'..='Z' => {
                    for _ in 0..count.take().unwrap_or(1) {
                        cells.push((row, col));
                        max_row = max_row.max(row + 1);
                        max_col = max_col.max(col + 1);
                        col += 1;
                    }
                }
                '$' => {
                    row += count.take().unwrap_or(1);
                    col = 0;
                }
                '!' => return Ok((cells, max_row, max_col)),
                c if c.is_whitespace() => {}
                c => return Err(format!("unexpected character in RLE: '{}'", c)),
            }
        }
    }

    Ok((cells, max_row, max_col))
}

/// Parses a rule such as "B3/S23" (Conway) or "B36/S23" (HighLife) into two
/// bitmasks: bit n set means "with n live neighbours".
fn parse_rule(rule: &str) -> Result<(u16, u16), String> {
    let mut birth = None;
    let mut survive = None;

    for part in rule.trim().split('/') {
        let part = part.trim();
        let mut chars = part.chars();
        let target = match chars.next().map(|c| c.to_ascii_uppercase()) {
            Some('B') => &mut birth,
            Some('S') => &mut survive,
            _ => return Err(format!("invalid rule '{}': use the B3/S23 format", rule)),
        };
        let mut mask = 0u16;
        for c in chars {
            match c.to_digit(10) {
                Some(n) if n <= 8 => mask |= 1 << n,
                _ => {
                    return Err(format!(
                        "invalid neighbour count '{}' in rule '{}'",
                        c, rule
                    ))
                }
            }
        }
        *target = Some(mask);
    }

    match (birth, survive) {
        (Some(b), Some(s)) => Ok((b, s)),
        _ => Err(format!("invalid rule '{}': use the B3/S23 format", rule)),
    }
}

fn format_rule(birth: u16, survive: u16) -> String {
    let digits = |mask: u16| -> String {
        (0..=8)
            .filter(|n| mask & (1 << n) != 0)
            .map(|n| char::from(b'0' + n as u8))
            .collect()
    };
    format!("B{}/S{}", digits(birth), digits(survive))
}

#[wasm_bindgen]
pub struct Universe {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
    /// Buffer for the next generation; swapped with `cells` on every tick,
    /// so ticking never allocates.
    next: Vec<Cell>,
    birth: u16,
    survive: u16,
    generation: u32,
    profiling: bool,
}

#[wasm_bindgen]
impl Universe {
    /// 128x128 universe with ~50% live cells.
    pub fn new() -> Universe {
        utils::set_panic_hook();
        let mut universe = Universe::with_size(DEFAULT_SIZE, DEFAULT_SIZE);
        universe.randomize(DEFAULT_DENSITY);
        universe
    }

    /// Empty universe (all cells dead) of the given size.
    pub fn with_size(width: u32, height: u32) -> Universe {
        let size = (width * height) as usize;
        Universe {
            width,
            height,
            cells: vec![Cell::Dead; size],
            next: vec![Cell::Dead; size],
            birth: 1 << 3,
            survive: (1 << 2) | (1 << 3),
            generation: 0,
            profiling: false,
        }
    }

    // ----- Simulation -----

    /// Advances one generation.
    pub fn tick(&mut self) {
        let _timer = Timer::new("Universe::tick", self.profiling);

        for row in 0..self.height {
            for col in 0..self.width {
                let idx = self.get_index(row, col);
                let neighbors = self.live_neighbor_count(row, col);
                let rule = match self.cells[idx] {
                    Cell::Alive => self.survive,
                    Cell::Dead => self.birth,
                };
                self.next[idx] = if rule & (1 << neighbors) != 0 {
                    Cell::Alive
                } else {
                    Cell::Dead
                };
            }
        }

        std::mem::swap(&mut self.cells, &mut self.next);
        self.generation += 1;
    }

    /// Advances `n` generations at once (useful for "fast forward").
    pub fn tick_many(&mut self, n: u32) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// Changes the rules, e.g. "B3/S23" (Conway), "B36/S23" (HighLife),
    /// "B2/S" (Seeds), "B3678/S34678" (Day & Night).
    pub fn set_rules(&mut self, rule: &str) -> Result<(), String> {
        let (birth, survive) = parse_rule(rule)?;
        self.birth = birth;
        self.survive = survive;
        Ok(())
    }

    /// Current rules in B/S notation.
    pub fn rules(&self) -> String {
        format_rule(self.birth, self.survive)
    }

    // ----- Whole-universe state -----

    /// Fills the universe at random; `density` is the chance (0.0 to 1.0) of
    /// each cell being alive.
    pub fn randomize(&mut self, density: f64) {
        for cell in self.cells.iter_mut() {
            *cell = if js_sys::Math::random() < density {
                Cell::Alive
            } else {
                Cell::Dead
            };
        }
        self.generation = 0;
    }

    /// New random distribution with the default density (50%).
    pub fn restart(&mut self) {
        self.randomize(DEFAULT_DENSITY);
    }

    /// Kills every cell.
    pub fn clear(&mut self) {
        self.cells.fill(Cell::Dead);
        self.generation = 0;
    }

    /// Inverts every cell (alive <-> dead).
    pub fn invert(&mut self) {
        self.cells.iter_mut().for_each(Cell::toggle);
    }

    /// Kept for compatibility with the old frontend; same as `invert`.
    pub fn toggle_live_cell(&mut self) {
        self.invert();
    }

    // ----- Editing -----

    pub fn toggle_cell(&mut self, row: u32, col: u32) {
        let idx = self.wrapped_index(row as i64, col as i64);
        self.cells[idx].toggle();
    }

    pub fn set_cell(&mut self, row: u32, col: u32, alive: bool) {
        let idx = self.wrapped_index(row as i64, col as i64);
        self.cells[idx] = if alive { Cell::Alive } else { Cell::Dead };
    }

    /// Inserts a pattern centred on (row, col). Wraps around the edges.
    pub fn insert_pattern(&mut self, pattern: Pattern, row: u32, col: u32) {
        self.insert_rle(pattern.rle(), row, col)
            .expect("built-in patterns are valid RLE");
    }

    /// Inserts any pattern in RLE format (LifeWiki and Golly use it), centred
    /// on (row, col). Wraps around the edges.
    pub fn insert_rle(&mut self, rle: &str, row: u32, col: u32) -> Result<(), String> {
        let (cells, height, width) = parse_rle(rle)?;
        let top = row as i64 - height / 2;
        let left = col as i64 - width / 2;
        for (r, c) in cells {
            let idx = self.wrapped_index(top + r, left + c);
            self.cells[idx] = Cell::Alive;
        }
        Ok(())
    }

    /// Shortcut for `insert_pattern(Pattern.Glider, row, col)`.
    pub fn create_glider(&mut self, row: u32, col: u32) {
        self.insert_pattern(Pattern::Glider, row, col);
    }

    // ----- Reading -----

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Resizes the universe; every cell becomes dead.
    pub fn set_width(&mut self, width: u32) {
        self.width = width;
        self.reset_buffers();
    }

    /// Resizes the universe; every cell becomes dead.
    pub fn set_height(&mut self, height: u32) {
        self.height = height;
        self.reset_buffers();
    }

    /// Pointer to the cell buffer in Wasm memory (1 byte per cell), for
    /// reading from JS without copying.
    pub fn cells(&self) -> *const Cell {
        self.cells.as_ptr()
    }

    /// Generations since the last reset.
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// Number of live cells.
    pub fn population(&self) -> u32 {
        self.cells.iter().filter(|&&c| c == Cell::Alive).count() as u32
    }

    pub fn render(&self) -> String {
        self.to_string()
    }

    /// Turns per-tick timing on or off in the browser console.
    pub fn set_profiling(&mut self, enabled: bool) {
        self.profiling = enabled;
    }
}

impl Default for Universe {
    fn default() -> Self {
        Universe::new()
    }
}

impl Universe {
    fn get_index(&self, row: u32, col: u32) -> usize {
        (row * self.width + col) as usize
    }

    /// Index with wrap-around: accepts negative coordinates or ones past the
    /// edges and wraps them onto the torus.
    fn wrapped_index(&self, row: i64, col: i64) -> usize {
        let r = row.rem_euclid(self.height as i64) as u32;
        let c = col.rem_euclid(self.width as i64) as u32;
        self.get_index(r, c)
    }

    fn live_neighbor_count(&self, row: u32, col: u32) -> u8 {
        let north = if row == 0 { self.height - 1 } else { row - 1 };
        let south = if row == self.height - 1 { 0 } else { row + 1 };
        let west = if col == 0 { self.width - 1 } else { col - 1 };
        let east = if col == self.width - 1 { 0 } else { col + 1 };

        [
            (north, west),
            (north, col),
            (north, east),
            (row, west),
            (row, east),
            (south, west),
            (south, col),
            (south, east),
        ]
        .iter()
        .map(|&(r, c)| self.cells[self.get_index(r, c)] as u8)
        .sum()
    }

    fn reset_buffers(&mut self) {
        let size = (self.width * self.height) as usize;
        self.cells = vec![Cell::Dead; size];
        self.next = vec![Cell::Dead; size];
        self.generation = 0;
    }

    /// The dead and alive values of the entire universe.
    pub fn get_cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Sets the given cells, as (row, col), to alive.
    pub fn set_cells(&mut self, cells: &[(u32, u32)]) {
        for &(row, col) in cells {
            let idx = self.get_index(row, col);
            self.cells[idx] = Cell::Alive;
        }
    }
}

impl fmt::Display for Universe {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for line in self.cells.chunks(self.width as usize) {
            for &cell in line {
                let symbol = if cell == Cell::Dead { '◻' } else { '◼' };
                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
