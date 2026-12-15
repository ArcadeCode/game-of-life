use crate::{TPS_HISTORIC, TPS_REFRESH_RATE};
use rand::prelude::*;
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use std::time::Instant;

struct Grid {
    cells: Vec<bool>,
    size: usize,
}

impl Grid {
    pub fn new_from_noise(size: usize, seed: u64) -> Grid {
        let mut grid = Grid {
            cells: vec![false; size * size],
            size,
        };

        let mut rng = StdRng::seed_from_u64(seed);

        for i in 0..size {
            for j in 0..size {
                grid.set(i, j, rng.random_bool(0.5));
            }
        }

        grid
    }

    fn set(&mut self, x: usize, y: usize, val: bool) {
        self.cells[x * self.size + y] = val;
    }

    fn get(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.size as i32 || y >= self.size as i32 {
            return false;
        }
        self.cells[x as usize * self.size + y as usize]
    }

    fn count_neighbor(&self, x: usize, y: usize) -> u8 {
        let (x, y) = (x as i32, y as i32);
        self.get(x - 1, y + 1) as u8
            + self.get(x, y + 1) as u8
            + self.get(x + 1, y + 1) as u8
            + self.get(x - 1, y) as u8
            + self.get(x + 1, y) as u8
            + self.get(x - 1, y - 1) as u8
            + self.get(x, y - 1) as u8
            + self.get(x + 1, y - 1) as u8
    }

    pub fn step(&mut self) {
        for i in 0..self.size {
            for j in 0..self.size {
                let neighbors = self.count_neighbor(i, j);
                if self.get(i as i32, j as i32) {
                    if neighbors < 2 || neighbors > 3 {
                        self.set(i, j, false);
                    }
                } else {
                    if neighbors == 3 {
                        self.set(i, j, true);
                    }
                }
            }
        }
    }

    pub fn print_grid(&self) {
        for i in 0..self.size {
            for j in 0..self.size {
                if self.get(i as i32, j as i32) {
                    print!("⬛");
                } else {
                    print!("🔲");
                }
            }
            println!();
        }
    }

    pub fn get_cells(&self) -> &Vec<bool> {
        return &self.cells;
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Game {
    last_tps: [f32; TPS_HISTORIC],
    tps: f32,
    tick_counted: u32, // Counted tick this second.
    total_tick: u64,   // Total tick counted since simulation start.
    now: Instant,
    size: usize,
    grid: Grid,
}

impl Game {
    #[allow(dead_code)]
    pub fn new(grid_size: usize) -> Game {
        return Game {
            last_tps: [100.0; TPS_HISTORIC],
            tps: 0.0,
            tick_counted: 0,
            total_tick: 0,
            now: Instant::now(),
            size: grid_size,
            grid: Grid {
                cells: vec![false; grid_size * grid_size],
                size: grid_size,
            },
        };
    }

    pub fn new_from_noise(grid_size: usize, seed: u64) -> Game {
        return Game {
            last_tps: [100.0; TPS_HISTORIC],
            tps: 0.0,
            tick_counted: 0,
            total_tick: 0,
            now: Instant::now(),
            size: grid_size,
            grid: Grid::new_from_noise(grid_size, seed),
        };
    }

    pub fn step(&mut self, repeat: u64, print_output: bool) {
        for i in 1..repeat {
            if self.now.elapsed().as_millis() > TPS_REFRESH_RATE {
                for i in (1..TPS_HISTORIC).rev() {
                    self.last_tps[i] = self.last_tps[i - 1]
                }
                let elapsed_secs = self.now.elapsed().as_secs_f32();
                self.last_tps[0] = self.tick_counted as f32 / elapsed_secs;

                self.tps = (self.last_tps.iter().sum::<f32>()) / TPS_HISTORIC as f32;

                self.now = Instant::now();
                self.tick_counted = 0;
            }

            println!("Iteration n°{}/{}", i + 1, repeat);
            println!("{:.2} tps", self.tps);

            if print_output {
                self.grid.print_grid();
            }
            self.grid.step();

            self.tick_counted += 1;
            self.total_tick += 1
        }
    }

    /// Getter to expose cells values from the grid without set Grid to public.
    pub fn get_cells(&self) -> &Vec<bool> {
        return &self.grid.cells;
    }

    pub fn get_size(&self) -> usize {
        return self.size;
    }

    pub fn get_total_tick(&self) -> u64 {
        return self.total_tick;
    }
}
