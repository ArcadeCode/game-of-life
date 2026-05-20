const GRID_SIZE: usize = 10;
const ITERATIONS: u32 = 100;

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
                    if (neighbors < 2 || neighbors > 3) {
                        self.cells[i][j] = false;
                    }
                } else {
                    if (neighbors == 3) {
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

use std::{env, time::Instant};

fn main() {
    unsafe { env::set_var("RUST_BACKTRACE", "1") };

    println!("Hello, world!");

    let mut grid = Grid{cells: [[false; GRID_SIZE]; GRID_SIZE]};

    grid.generate_noise(42);
    let mut last_sps: [f32; 10] = [100.0; 10];
    let mut sps: f32 = 0.0; // Step per second computed
    let mut step_counted: u32 = 0;
    let mut now: std::time::Instant = Instant::now();

    for i in 1..ITERATIONS {
        if now.elapsed().as_millis() > 100 {
            for i in (1..10).rev() {
                last_sps[i] = last_sps[i-1]
            }
            last_sps[0] = (step_counted / 60) as f32;

            sps = (last_sps.iter().sum::<f32>()) / 10.0;
            
            now = Instant::now();
            step_counted = 0;
        }
        println!("Iteration n°{}/{}", i, ITERATIONS);
        println!("{} sps", sps);
        
        grid.print_grid();
        grid.step();

        step_counted += 1;
    }


}
