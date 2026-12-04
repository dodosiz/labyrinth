# RPG prototype

A small, keyboard-controlled 2D Windows RPG prototype built with Rust and Macroquad.
Move around the clearing, talk to the guide, and try a turn-based battle.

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
- E: talk to the nearby guide.
- Enter: start the battle.
- Space: attack.
- Enter after the battle: return to the clearing.
