# Game of life projet v2
This project is a new implementation of my old previous Game Of Life python project with Rust.

## Goals
- Write a complete Rust project with idiomatic code, safe and commented.
- Having a Terminal output & GUI output.
- Having more steps by seconds than the previous Python version.
- Possibility to draw into the canvas.

## What about the old design ?
The terminal system is now handle by [clap](https://crates.io/crates/clap) crate.
The old Python version of the project, which will be called the "Python Engine" is always accessible using the `game-of-life.exe --engine python`. When sending this parameter, Rust execute the python engine and send to python all the parameters.

## Parameters
- `--size` A square grid, by default `10`.
- `--seed` seed for the randomness.
- `--iteration` number of iterations to... iterate.
- `--no-gui` print into a terminal interface.
- `--engine` what engine to use, by default `rust` but you can use `python` old one if you want.

## GUI goals
In the graphic interface, new actions need to be possible :
- Zoom up/down into the grid.
- Pause/Play button.
- Add iteration, endless iteration and iteration per seconds parameters.
- Draw button.

## How do speed up and optimize
> [!WARNING]
> This section compute all my research on optimizing the GoL but, the final idea maybe not optimal, do you own research.

### Group Packets
The grid of the GoL project contain only cells of 2 states : `0` or `1`, the first optimize I think of is to do 8 bit groups to allocate only 1 octet for 8 cells, this significantly reduce the memory allocation.

### Lazy refresh
We are sure than some part of the grid will not change of state during the update, if there is no cell in a 2 cells ray around the current cell, she cannot be change, using this simple rule we can actively reduce the computing of the next step.