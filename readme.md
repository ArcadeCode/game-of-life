# Conway's Game Of Life personal implementations
![Python](https://img.shields.io/badge/Python-3.x-blue)
![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)
![Version](https://img.shields.io/badge/version-v2.0-green)

A personal implementation of [Conway's Game of Life](https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life). Also my learning sandbox for Rust. 

![Screenshot1](./imgs/no-gui.png)

*This is how the terminal view looks without the GUI.*



Two implementations of GOL in Rust & Python with in terminal view and window interface using respectively egui & pygame.

## Dependencies
- Python 3.x
- Pygame 2.6.x
- Rust 2024 edition
- Cargo ([see Cargo.toml for used crates](./Cargo.toml))

Install dependencies with:
```sh
pip install pygame
```

## How to run ?
Clone the repo:
```sh
git clone https://github.com/ArcadeCode/game-of-life.git
cd ./game-of-life/
```

Compile using Cargo:
```sh
cargo build --release
./target/release/game-of-life --help 
```

Use example:
```sh
./target/release/game-of-life --noise --seed 42 --iterations 100 --print --engine rust
# Generate noisy grid using 42 as the seed
# Compute 100 iterations
# Show an input in the terminal
# Use the Rust engine
```

![Example output](./imgs/example.png)

> [!NOTE]
> When using Rust engine, don't forget to specify `-n` or `--noise` when generating the grid if you want to generate a "cell soup" before starting the simulation.


![Screenshot2](./imgs/gui.png)
*This is the GUI version of the simulation using Pygame.*

## Licence
Under the [MIT licence](./licence.md).

## Changelog:
- **v2.0**
    - Added Rust engine
    - Separate engines
    - Now the CLI run using Rust
- **v1.1**
    - Added GUI with pygame
    - Added zoom and pan functionality in the simulation
    - Added `--usingGui` parameter to toggle the GUI interface
- **v1.0**
    - Initial release
    - Added parameters like `--seed` to manipulate the seed of the initial generation.