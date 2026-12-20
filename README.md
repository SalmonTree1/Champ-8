<div align="center">

  <h1>Champ-8</h1>

  <p>
    <strong>A compact, readable CHIP-8 emulator in Rust built to run classic ROMs at 60 FPS while serving as a systems-programming stepping stone toward larger projects.</strong>
  </p>

  <p>
    <a href="https://github.com/SalmonTree1/champ8/issues">Issues</a>
    &middot;
    <a href="./LICENSE">License</a>
  </p>

  <p>
    <a href="./LICENSE">
      <img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="License" />
    </a>
  </p>
</div>

---

## Overview & Why

`champ8` implements a self-contained CHIP-8 Fetch–Decode–Execute loop in Rust using `minifb` for windowing and `rand` for `Cxnn` random byte generation. It prioritizes clarity and standard CHIP-8 hardware constraints over external emulator frameworks or per-ROM quirk configuration.

- **Target audience:** Beginners learning Rust and CPU emulation who want a small, self-contained Fetch–Decode–Execute codebase.
- **Core stack / surfaces:** Rust (`edition = "2024"` in `Cargo.toml`), `minifb = "0.29"`, `rand = "0.8"`; desktop window binary (`src/main.rs`).
- **Non-goals:**
  - Full SUPER-CHIP (SCHIP) or XO-CHIP extensions (hi-res modes, audio buffers, multi-plane graphics, extra opcodes).
  - A per-ROM quirk-toggle UI or configuration system in v0.1.0.
  - Audio synthesis or backend output in v0.1.0 (`sound_timer` decrements with no speaker output).
  - Cycle-accurate RCA 1802 COSMAC VIP hardware simulation.

## Key Features

- **Standard CHIP-8 core:** 4 KB RAM (`0x200` ROM entry), 16 `V` registers, index register `I`, call stack, `delay_timer` / `sound_timer`, and the 35-opcode `step()` match dispatch.
- **Display & scaling:** 64×32 monochrome XOR framebuffer (`Dxyn` with `VF` collision detection and edge clipping) scaled 10× to 640×320 at 60 FPS (`CYCLES_PER_FRAME = 10`).
- **Built-in fontset & keypad:** Hex sprites `0x0`–`0xF` loaded at `0x050..0x09F` and QWERTY-to-hex input mapping (`1 2 3 4`, `Q W E R`, `A S D F`, `Z X C V`).
- **Fallback ROM:** Runs a built-in `'F'` test ROM when launched without a ROM path.

## Supported Platforms & Targets

| Surface / Target | Status | Minimum Requirements & Notes |
| :--- | :--- | :--- |
| Desktop (`minifb`) | Supported | Recent supported Linux (X11/Wayland + `xkbcommon` dev/runtime libs), macOS, and Windows with Rust toolchain |

## Quick Start

> **Prerequisites:** Rust toolchain matching `Cargo.toml` (`edition = "2024"`, `rand = "0.8"`, `minifb = "0.29"`); on Linux, OS windowing/input packages such as `libxkbcommon-dev` and Wayland/X11 libraries.

```bash
git clone [https://github.com/](https://github.com/)<your-github-username>/champ8.git
cd champ8
cargo run

```

To build a release binary from source:

```bash
cargo build --release

```

## Usage

Pass an optional path to a `.ch8` ROM file:

```bash
cargo run -- path/to/rom.ch8

```

If no path is provided, `champ8` loads an internal test ROM that draws `'F'` and loops at `0x20A`, printing usage info to stdout.

### Controls

| CHIP-8 Key | QWERTY Key | CHIP-8 Key | QWERTY Key |
| --- | --- | --- | --- |
| `0x0` | `X` | `0x8` | `S` |
| `0x1` | `1` | `0x9` | `D` |
| `0x2` | `2` | `0xA` | `Z` |
| `0x3` | `3` | `0xB` | `C` |
| `0x4` | `Q` | `0xC` | `4` |
| `0x5` | `W` | `0xD` | `R` |
| `0x6` | `E` | `0xE` | `F` |
| `0x7` | `A` | `0xF` | `V` |

Press `ESC` or close the window to exit.

### Emulator Semantics & Quirks (v0.1.0)

* **`8xy6` / `8xyE`:** Shifts `v[x]` in place and stores the shifted-out bit in `v[0xF]`.
* **`Fx55` / `Fx65`:** Copies `v[0..=x]` to/from `ram[i..=i+x]` without mutating `self.i`.
* **`Bnnn`:** Jumps to `nnn + (v[0] as u16)`.
* **`Dxyn`:** XOR-draws 8-bit rows, sets `v[0xF]` on erase, and clips at `DISPLAY_WIDTH` (64) and `DISPLAY_HEIGHT` (32).

## Architecture & Project Structure

```text
.
├── Cargo.toml
├── LICENSE
├── README.md
└── src/
    └── main.rs

```

* **State & loop:** `Chip8` holds memory, registers, timers, stack, keypad state, and the boolean display buffer; `main()` initializes `minifb`, loads the ROM, runs `CYCLES_PER_FRAME` calls to `emu.step()`, ticks timers at 60 FPS, and blits the scaled `u32` buffer.

## Development, Testing & Quality

```bash
cargo check
cargo test

```

No unit or integration test files are currently present in `src/`.

## Troubleshooting & FAQ

* **ROM too large panic:** `load_rom()` asserts `data.len() <= ram.len() - 0x200`; verify the ROM fits in CHIP-8 memory.
* **Stack underflow on `00EE`:** `step()` panics if `00EE` executes with an empty call stack.
* **Unimplemented opcode panic:** Any opcode outside the implemented 35-instruction match arms panics with its hex value.
* **Window creation / Linux libs:** Confirm `minifb` system dependencies (X11/Wayland and `xkbcommon`) are installed.

## Roadmap & Known Limitations

* [ ] Audio backend for `sound_timer` (for example, optional `rodio` or `cpal` square-wave output while `sound_timer > 0`).
* [ ] Automated unit and ROM test suite.
* [ ] Capture and commit terminal/window screenshots or demo media.
* **Known limitations:** Source/GitHub-release distribution only (not verified on crates.io); no audio output; no SCHIP/XO-CHIP extensions or per-ROM quirk toggles; TODO: confirm whether Cargo.toml should stay on rand = "0.8" or match earlier rand = "0.10" / edition 2021 notes.

## Contributing & Support

1. Open an issue first for non-trivial changes or architecture shifts.
2. Branch from the default branch, keep changes scoped, and run `cargo check` / `cargo test`.
3. Submit a pull request with reproduction steps or screenshots for display changes.

## License & Acknowledgments

* **License:** MIT License (`Copyright (c) 2026 鲑鱼树`, see [LICENSE](https://www.google.com/search?q=./LICENSE)).

