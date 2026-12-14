use minifb::{Key, Window, WindowOptions};
use std::env;
use std::fs;

const DISPLAY_WIDTH: usize = 64;
const DISPLAY_HEIGHT: usize = 32;
const SCALE: usize = 10;
const WINDOW_WIDTH: usize = DISPLAY_WIDTH * SCALE; // 640
const WINDOW_HEIGHT: usize = DISPLAY_HEIGHT * SCALE; // 320
const CYCLES_PER_FRAME: usize = 10; // ~600 instructions/sec at 60 FPS

const COLOR_ON: u32 = 0x00FF_FFFF; // bright white pixel (0x00RRGGBB for minifb)
const COLOR_OFF: u32 = 0x0010_141C; // dark slate background

fn welcome() {
    let logo = r#"
╭─╴╷ ╷╭─╮╭┬╮╭─╮   ╭─╮
│  ├─┤├─┤│││├─╯╶─╴├─┤
╰─╴╵ ╵╵ ╵╵ ╵╵     ╰─╯
a small CHIP-8 emulator
    "#;

    println!("{}", logo);
}

const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];

pub struct Chip8 {
    pub ram: [u8; 4096],
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub stack: Vec<u16>,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub display: [bool; DISPLAY_WIDTH * DISPLAY_HEIGHT],
    pub keys: [bool; 16],
}

impl Chip8 {
    pub fn new() -> Self {
        let mut emu = Self {
            ram: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: Vec::new(),
            delay_timer: 0,
            sound_timer: 0,
            display: [false; DISPLAY_WIDTH * DISPLAY_HEIGHT],
            keys: [false; 16],
        };

        // Load built-in hex character sprites into interpreter memory (0x050..0x09F)
        emu.ram[0x050..0x0A0].copy_from_slice(&FONTSET);
        emu
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        let max_len = self.ram.len() - 0x200;
        assert!(
            data.len() <= max_len,
            "ROM too large ({} bytes > {} bytes max)",
            data.len(),
            max_len
        );
        self.ram[0x200..0x200 + data.len()].copy_from_slice(data);
    }

    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }

    pub fn step(&mut self) {
        // 1. FETCH: read 2 big-endian bytes at PC and advance PC by 2
        let addr = self.pc as usize;
        let hi = self.ram[addr] as u16;
        let lo = self.ram[addr + 1] as u16;
        let opcode: u16 = (hi << 8) | lo;
        self.pc = self.pc.wrapping_add(2);

        // 2. DECODE: split the 16-bit opcode into nibbles, byte, and 12-bit address
        let d1 = (opcode & 0xF000) >> 12;
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as u8;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        // 3. EXECUTE: match the decoded instruction pattern
        match (d1, x, y, n) {
            // 00E0: Clear screen
            (0x0, 0x0, 0xE, 0x0) => {
                self.display = [false; DISPLAY_WIDTH * DISPLAY_HEIGHT];
            }
            // 00EE: Return from subroutine
            (0x0, 0x0, 0xE, 0xE) => {
                self.pc = self.stack.pop().expect("Stack underflow on 00EE");
            }
            // 0nnn: Legacy SYS routine (no-op on modern CHIP-8)
            (0x0, _, _, _) => {}

            // 1nnn: Jump to nnn
            (0x1, _, _, _) => {
                self.pc = nnn;
            }
            // 2nnn: Call subroutine at nnn
            (0x2, _, _, _) => {
                self.stack.push(self.pc);
                self.pc = nnn;
            }
            // 3xnn: Skip next instruction if Vx == nn
            (0x3, _, _, _) => {
                if self.v[x] == nn {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 4xnn: Skip next instruction if Vx != nn
            (0x4, _, _, _) => {
                if self.v[x] != nn {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 5xy0: Skip next instruction if Vx == Vy
            (0x5, _, _, 0x0) => {
                if self.v[x] == self.v[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 6xnn: Set Vx = nn
            (0x6, _, _, _) => {
                self.v[x] = nn;
            }
            // 7xnn: Set Vx = Vx + nn (wrapping)
            (0x7, _, _, _) => {
                self.v[x] = self.v[x].wrapping_add(nn);
            }

            // 8xy*: Register-to-register math and bitwise operations
            (0x8, _, _, 0x0) => {
                self.v[x] = self.v[y];
            }
            (0x8, _, _, 0x1) => {
                self.v[x] |= self.v[y];
            }
            (0x8, _, _, 0x2) => {
                self.v[x] &= self.v[y];
            }
            (0x8, _, _, 0x3) => {
                self.v[x] ^= self.v[y];
            }
            (0x8, _, _, 0x4) => {
                let (sum, carry) = self.v[x].overflowing_add(self.v[y]);
                self.v[x] = sum;
                self.v[0xF] = if carry { 1 } else { 0 };
            }
            (0x8, _, _, 0x5) => {
                let (diff, borrow) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = diff;
                self.v[0xF] = if !borrow { 1 } else { 0 };
            }
            (0x8, _, _, 0x6) => {
                let lsb = self.v[x] & 0x1;
                self.v[x] >>= 1;
                self.v[0xF] = lsb;
            }
            (0x8, _, _, 0x7) => {
                let (diff, borrow) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = diff;
                self.v[0xF] = if !borrow { 1 } else { 0 };
            }
            (0x8, _, _, 0xE) => {
                let msb = (self.v[x] & 0x80) >> 7;
                self.v[x] <<= 1;
                self.v[0xF] = msb;
            }

            // 9xy0: Skip next instruction if Vx != Vy
            (0x9, _, _, 0x0) => {
                if self.v[x] != self.v[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // Annn: Set I = nnn
            (0xA, _, _, _) => {
                self.i = nnn;
            }
            // Bnnn: Jump to nnn + V0
            (0xB, _, _, _) => {
                self.pc = nnn.wrapping_add(self.v[0] as u16);
            }
            // Cxnn: Set Vx = random_u8 & nn
            (0xC, _, _, _) => {
                let rng: u8 = rand::random();
                self.v[x] = rng & nn;
            }
            // Dxyn: Draw n-byte sprite at (Vx, Vy) using XOR and set VF on pixel erase
            (0xD, _, _, _) => {
                let x_coord = (self.v[x] as usize) % DISPLAY_WIDTH;
                let y_coord = (self.v[y] as usize) % DISPLAY_HEIGHT;
                self.v[0xF] = 0;

                for row in 0..(n as usize) {
                    let py = y_coord + row;
                    if py >= DISPLAY_HEIGHT {
                        break;
                    }
                    let sprite_byte = self.ram[(self.i as usize) + row];

                    for col in 0..8 {
                        let px = x_coord + col;
                        if px >= DISPLAY_WIDTH {
                            break;
                        }
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let idx = py * DISPLAY_WIDTH + px;
                            if self.display[idx] {
                                self.v[0xF] = 1;
                            }
                            self.display[idx] ^= true;
                        }
                    }
                }
            }

            // Ex**: Skip based on whether hex key (Vx & 0x0F) is pressed or not
            (0xE, _, 0x9, 0xE) => {
                let key = (self.v[x] & 0x0F) as usize;
                if self.keys[key] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            (0xE, _, 0xA, 0x1) => {
                let key = (self.v[x] & 0x0F) as usize;
                if !self.keys[key] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }

            // Fx**: Timers, keypad wait, index math, BCD, and memory dump/load
            (0xF, _, 0x0, 0x7) => {
                self.v[x] = self.delay_timer;
            }
            (0xF, _, 0x0, 0xA) => {
                if let Some(pressed_key) = self.keys.iter().position(|&k| k) {
                    self.v[x] = pressed_key as u8;
                } else {
                    // No key pressed yet: step PC back by 2 so this instruction runs again
                    self.pc = self.pc.wrapping_sub(2);
                }
            }
            (0xF, _, 0x1, 0x5) => {
                self.delay_timer = self.v[x];
            }
            (0xF, _, 0x1, 0x8) => {
                self.sound_timer = self.v[x];
            }
            (0xF, _, 0x1, 0xE) => {
                self.i = self.i.wrapping_add(self.v[x] as u16);
            }
            (0xF, _, 0x2, 0x9) => {
                let digit = (self.v[x] & 0x0F) as u16;
                self.i = 0x050 + (digit * 5);
            }
            (0xF, _, 0x3, 0x3) => {
                let val = self.v[x];
                let base = self.i as usize;
                self.ram[base] = val / 100;
                self.ram[base + 1] = (val / 10) % 10;
                self.ram[base + 2] = val % 10;
            }
            (0xF, _, 0x5, 0x5) => {
                let base = self.i as usize;
                for idx in 0..=x {
                    self.ram[base + idx] = self.v[idx];
                }
            }
            (0xF, _, 0x6, 0x5) => {
                let base = self.i as usize;
                for idx in 0..=x {
                    self.v[idx] = self.ram[base + idx];
                }
            }

            _ => {
                panic!("Unimplemented opcode: {:#06X}", opcode);
            }
        }
    }
}

// Maps standard QWERTY keys to the 16 CHIP-8 hex keys (0x0..=0xF)
fn update_keys(window: &Window, keys: &mut [bool; 16]) {
    let key_map: [(Key, usize); 16] = [
        (Key::X, 0x0),
        (Key::Key1, 0x1),
        (Key::Key2, 0x2),
        (Key::Key3, 0x3),
        (Key::Q, 0x4),
        (Key::W, 0x5),
        (Key::E, 0x6),
        (Key::A, 0x7),
        (Key::S, 0x8),
        (Key::D, 0x9),
        (Key::Z, 0xA),
        (Key::C, 0xB),
        (Key::Key4, 0xC),
        (Key::R, 0xD),
        (Key::F, 0xE),
        (Key::V, 0xF),
    ];

    for (win_key, chip8_idx) in key_map {
        keys[chip8_idx] = window.is_key_down(win_key);
    }
}

// Scales the 64x32 boolean display up by SCALE (10x) into a 640x320 pixel buffer
fn render_display(display: &[bool; DISPLAY_WIDTH * DISPLAY_HEIGHT], buffer: &mut [u32]) {
    for py in 0..DISPLAY_HEIGHT {
        for px in 0..DISPLAY_WIDTH {
            let color = if display[py * DISPLAY_WIDTH + px] {
                COLOR_ON
            } else {
                COLOR_OFF
            };

            for sy in 0..SCALE {
                for sx in 0..SCALE {
                    let win_x = px * SCALE + sx;
                    let win_y = py * SCALE + sy;
                    buffer[win_y * WINDOW_WIDTH + win_x] = color;
                }
            }
        }
    }
}

fn main() {
    welcome();

    // 1. Create window (64x32 scaled 10x to 640x320)
    let mut window = Window::new(
        "CHIP-8 Emulator (ESC to quit)",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| panic!("Window creation failed: {}", e));

    window.set_target_fps(60);

    // 2. Initialize hardware state and load ROM
    let mut emu = Chip8::new();
    println!("PC: {:#X}, Font[0]: {:#X}", emu.pc, emu.ram[0x050]);

    let rom_path = env::args().nth(1);
    if let Some(path) = rom_path {
        let rom_bytes = fs::read(&path).unwrap_or_else(|e| panic!("Failed to read '{}': {}", path, e));
        emu.load_rom(&rom_bytes);
        println!("Loaded ROM '{}' ({} bytes)", path, rom_bytes.len());
    } else {
        // Fallback test ROM when run without a file argument: draws 'F' and loops at 0x20A
        let dummy_rom = [
            0x60, 0x0A, // V0 = 10
            0x61, 0x05, // V1 = 5
            0x80, 0x14, // V0 = V0 + V1 (15)
            0xF0, 0x29, // I = font sprite for V0 (0xF -> 0x09B)
            0xD0, 0x15, // Draw 5-row sprite at (V0, V1)
            0x12, 0x0A, // Jump to 0x20A
        ];
        emu.load_rom(&dummy_rom);
        println!("No ROM path passed; running built-in 'F' test ROM. Usage: cargo run -- path/to/rom.ch8");
    }

    let mut frame_buffer: Vec<u32> = vec![COLOR_OFF; WINDOW_WIDTH * WINDOW_HEIGHT];

    // 3. Main 60 FPS emulation loop
    while window.is_open() && !window.is_key_down(Key::Escape) {
        update_keys(&window, &mut emu.keys);

        for _ in 0..CYCLES_PER_FRAME {
            emu.step();
        }

        emu.tick_timers();
        render_display(&emu.display, &mut frame_buffer);

        window
            .update_with_buffer(&frame_buffer, WINDOW_WIDTH, WINDOW_HEIGHT)
            .unwrap_or_else(|e| panic!("Window update failed: {}", e));
    }
}
