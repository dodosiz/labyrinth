# Portal Labyrinth

A small, keyboard-controlled 2D labyrinth game built with Rust and Macroquad.
Complete ten increasingly challenging stages by reaching each golden exit
before its 60-second timer runs out. Walls block your path, and stepping onto
a portal transports you to its matching color and letter. Later stages add
more portal pairs, misleading routes, and red X traps. Touching a trap or
running out of time immediately restarts the current stage with a message.
Synthesized sci-fi sound effects accompany portal jumps, traps, stage starts,
and victories.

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
- Step onto a portal to travel to the other portal with the same color and
  letter. Leave the destination portal before using it again.
- Avoid red X traps: they restart the current stage.
- Enter after completing a stage: advance to the next stage.
- After completing all ten stages, the game exits automatically after the
  celebration.
