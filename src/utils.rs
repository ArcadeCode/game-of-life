use crate::{engine::Game, interface};
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;
use std::path::Path;
use std::result::Result;

pub struct GolFormat {
    /*
    Game Of Life simple serializer/parser, can load/save a Game struct into a json file.

    WARNING: This format isn't recommended for big GoL integration, it just a simple
    basic parser. for my own GoL integration, can be rework.

    TODO: List of todos :
        - Use a binary format rather than JSON for space efficiency and speed boost.
        - Implement a update() function to speed up saving process on already generated files.
        - Add a import()/export() functions to communicate with more advance tools such as Golly.
    */
}

impl GolFormat {
    fn _read_game_from_file<P: AsRef<Path>>(path: P) -> Result<Game, Box<dyn Error>> {
        // Open the file in read-only mode with buffer.
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        // Read the JSON contents of the file as an instance of `Game`.
        let game = serde_json::from_reader(reader)?;

        // Return the `Game`.
        Ok(game)
    }

    pub fn save(game: Game, location: &str) -> Result<()> {
        let mut file = File::create(location).map_err(op);

        match file {
            Ok(f) => {
                let parsed_value = serde_json::to_string_pretty(&game);

                match parsed_value {
                    Ok(content) => {
                        f.write_all(content.as_bytes());
                        Ok(())
                    }
                    Err(e) => {
                        return Err(format!(
                            "An error occurred when serialize {} at {} : {}",
                            game, location, e
                        ));
                    }
                }
            }
            Err(e) => {
                return Err(format!(
                    "An error occurred when saving {} : {}",
                    location, e
                ));
            }
        }
    }

    pub fn load(location: &str) -> Result<Game> {
        let content = GolFormat::_read_game_from_file(location);

        match content {
            Ok(game) => return Ok(game),
            Err(e) => {
                return Err(format!(
                    "An error occurred during the parsing of {} : {}",
                    location, e
                ));
            }
        }
    }
}
