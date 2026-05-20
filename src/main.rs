const GRID_SIZE: usize = 30;
const TPS_HISTORIC: usize = 3;
const TPS_REFRESH_RATE: u128 = 10;

pub struct Grid {
    cells: [[bool; GRID_SIZE]; GRID_SIZE],
}

impl Grid {

    /**
     * Access a cell of the grid without overflow due to grid access.
     */
    fn safe_get(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= GRID_SIZE as i32 || y >= GRID_SIZE as i32 {
        return false;
        } else {
            return self.cells[x as usize][y as usize];
        }
    }

    fn count_neighbor(&self, x: usize, y: usize) -> u8 {
        let (x, y) = (x as i32, y as i32);
        let mut count: u8 = 0;

        if (self.safe_get(x-1, y+1)) == true {count += 1;}
        if (self.safe_get(x, y+1)) == true {count += 1;}
        if (self.safe_get(x+1, y+1)) == true {count += 1;}

        if (self.safe_get(x-1, y)) == true {count += 1;}
        if (self.safe_get(x+1, y)) == true {count += 1;}
        
        if (self.safe_get(x-1, y-1)) == true {count += 1;}
        if (self.safe_get(x, y-1)) == true {count += 1;}
        if (self.safe_get(x+1, y-1)) == true {count += 1;}

        return count;
    }

    pub fn step(&mut self) {
        for i in 0..GRID_SIZE {
            for j in 0..GRID_SIZE {
                let neighbors: u8 = self.count_neighbor(i, j);

                if self.cells[i][j] == true {
                    if neighbors < 2 || neighbors > 3 {
                        self.cells[i][j] = false;
                    }
                } else {
                    if neighbors == 3 {
                        self.cells[i][j] = true;
                    }
                }
            }
        }
    }

    pub fn generate_noise(&mut self, seed: u64) {
        use rand::prelude::*;
        use rand::rngs::StdRng;

        let mut rng = StdRng::seed_from_u64(seed);

        for i in 0..GRID_SIZE {
            for j in 0..GRID_SIZE {
                self.cells[i][j] = rng.random_bool(0.5);
            }}
    }

    pub fn print_grid(&self) {
        for i in 0..GRID_SIZE {
            for j in 0..GRID_SIZE {
                if self.cells[i][j] == false {
                    print!("🔲");
                } else {
                    print!("⬛");
                }
            }
            println!();
        }
    }
}

struct Game {
    last_tps: [f32; TPS_HISTORIC],
    tps: f32,
    tick_counted: u32, // Counted tick this second.
    now: Instant,
    grid: Grid
}

impl Game {
    pub fn new() -> Game {
        return Game {
            last_tps: [100.0; TPS_HISTORIC],
            tps: 0.0,
            tick_counted: 0,
            now: Instant::now(),
            grid: Grid{cells: [[false; GRID_SIZE]; GRID_SIZE]}
        }
    }

    pub fn step(&mut self, repeat: u64, print_output: bool) {
        for i in 1..repeat {

            if self.now.elapsed().as_millis() > TPS_REFRESH_RATE {
                for i in (1..TPS_HISTORIC).rev() {
                    self.last_tps[i] = self.last_tps[i-1]
                }
                let elapsed_secs = self.now.elapsed().as_secs_f32();
                self.last_tps[0] = self.tick_counted as f32 / elapsed_secs;

                self.tps = (self.last_tps.iter().sum::<f32>()) / TPS_HISTORIC as f32;
                
                self.now = Instant::now();
                self.tick_counted = 0;
            }

            println!("Iteration n°{}/{}", i+1, repeat);
            println!("{:.2} tps", self.tps);
            
            if print_output {
                self.grid.print_grid();
            }
            self.grid.step();

            self.tick_counted += 1;
        }
    }
}

use std::{time::Instant};

fn main() {
    println!("Hello, world!");

    let mut game = Game::new();
    game.grid.generate_noise(42);

    game.step(500, false);


}
