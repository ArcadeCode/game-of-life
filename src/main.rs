use std::fmt;

use clap::{Parser, ValueEnum};

const TPS_HISTORIC: usize = 3;
const TPS_REFRESH_RATE: u128 = 10;

#[derive(Parser, Debug, Clone, ValueEnum)]
enum Engine {
    Rust,
    Python,
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Engine::Python => write!(f, "python"),
            Engine::Rust => write!(f, "rust"),
        }
    }
}

/// Conway's Game of life implementation.
#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = "Conway's Game of life implementation with GUI backend by Rust or Python of choice."
)]
struct Args {
    /// Size of the squared grid
    #[arg(short, long, default_value_t = 10)]
    size: usize,

    /// Iterations of the grid to generate
    #[arg(short, long, default_value_t = 100)]
    iterations: u64,

    /// Seed used when generating grid noise
    #[arg(long, default_value_t = 42)]
    seed: u64,

    /// Print output using emojis in the terminal
    #[arg(long, default_value_t = false)]
    print: bool,

    /// Don't open the GUI
    #[arg(long, default_value_t = false)]
    no_gui: bool,

    /// Engine to use
    #[arg(long, default_value_t = Engine::Rust)]
    engine: Engine,

    /// Start using a noisy grid
    #[arg(short, long, default_value_t = false)]
    noise: bool,
}

mod engine;
mod gui;

use engine::Game;
use gui::GameApp;

fn main() {
    let args = Args::parse();

    match args.engine {
        Engine::Rust => {
            let mut game: Game;

            if args.noise {
                game = Game::new_from_noise(args.size, args.seed);
            } else {
                game = Game::new(args.size);
            }

            if args.no_gui {
                game.step(args.iterations, args.print);
            } else {
                let native_options = eframe::NativeOptions::default();
                let _ = eframe::run_native(
                    "Conway GoL",
                    native_options,
                    Box::new(|cc| Ok(Box::new(GameApp::new(cc, Some(game))))),
                );
            }
        }

        Engine::Python => {
            /*
            When the old Python is selected we just dump args to the python
            program.
             */
            let python = if cfg!(target_os = "windows") {
                "python"
            } else {
                "python3"
            };

            std::process::Command::new(python)
                .arg("./src/python/main.py")
                .arg("--size")
                .arg(args.size.to_string())
                .arg("--iterations")
                .arg(args.iterations.to_string())
                .arg("--seed")
                .arg(args.seed.to_string())
                .arg("--activateGui")
                .arg((!args.no_gui).to_string()) // ← inversé
                .status()
                .expect("Impossible de lancer Python");
        }
    }
}
