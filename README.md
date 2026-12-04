# Portal Labyrinth

A small, keyboard-controlled 2D labyrinth game built with Rust and Macroquad.
Complete ten increasingly challenging stages by reaching each golden exit
before its 60-second timer runs out. Walls block your path, and stepping onto
a portal transports you to its matching color.

## Requirements

- [Rust and Cargo](https://rustup.rs/). The default Windows MSVC toolchain also
  requires the Visual Studio C++ build tools.

## Run on Windows

From the project directory:

```powershell
cargo run
```

To build a standalone executable:

```powershell
cargo build --release
.\target\release\rpg.exe
```

Cargo needs internet access to download dependencies on the first build. The
game itself runs locally without a browser or server.

## Controls

- WASD or arrow keys: move.
- Step onto a cyan or pink portal to travel to the other portal of that color.
  Leave the destination portal before using it again.
- Enter after completing a stage: advance to the next stage.
- Enter after running out of time: retry the current stage.
- Enter after completing all ten stages: start again from stage 1.
