use std::fs;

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
    pub display: [bool; 64 * 32],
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
            display: [false; 64 * 32],
            keys: [false; 16]
        };

        emu.ram[0x050..0x0A0].copy_from_slice(&FONTSET);
        emu
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.ram[0x200..0x200 + data.len()].copy_from_slice(&data);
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
        let addr = self.pc as usize;
        let hi = self.ram[addr] as u16;
        let lo = self.ram[addr + 1] as u16;
        let opcode: u16 = (hi << 8) | lo;
        self.pc = self.pc.wrapping_add(2);

        let d1 = (opcode & 0xF000) >> 12;
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as u8;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        match (d1, x, y, n) {
            // 00E0: Clear display
            (0x0, 0x0, 0xE, 0x0) => {
                self.display = [false; 64 * 32];
            }
            // 00EE: Return from subroutine
            (0x0, 0x0, 0xE, 0xE) => {
                self.pc = self.stack.pop().expect("Stack underflow on 00EE");
            }
            // 0nnn: SYS addr (ignored on modern interpreters)
            (0x0, _, _, _) => {}

            // 1nnn: Jump to address nnn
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

            // 8xy*: Register ALU operations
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
            // Cxnn: Set Vx = random byte AND nn
            (0xC, _, _, _) => {
                let rng: u8 = rand::random();
                self.v[x] = rng & nn;
            }
            // Dxyn: Draw n-byte sprite at (Vx, Vy)
            (0xD, _, _, _) => {
                let x_coord = (self.v[x] as usize) % 64;
                let y_coord = (self.v[y] as usize) % 32;
                self.v[0xF] = 0;

                for row in 0..(n as usize) {
                    let py = y_coord + row;
                    if py >= 32 {
                        break;
                    }
                    let sprite_byte = self.ram[(self.i as usize) + row];

                    for col in 0..8 {
                        let px = x_coord + col;
                        if px >= 64 {
                            break;
                        }
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let idx = py * 64 + px;
                            if self.display[idx] {
                                self.v[0xF] = 1;
                            }
                            self.display[idx] ^= true;
                        }
                    }
                }
            }

            // Ex**: Keyboard skip operations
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

            // Fx**: Timers, memory, and BCD operations
            (0xF, _, 0x0, 0x7) => {
                self.v[x] = self.delay_timer;
            }
            (0xF, _, 0x0, 0xA) => {
                if let Some(pressed_key) = self.keys.iter().position(|&k| k) {
                    self.v[x] = pressed_key as u8;
                } else {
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

fn main() {
    welcome();

    // 1. testing hardware state
    let mut emu = Chip8::new();
    println!("PC: {:#X}, Font[0]: {:#X}", emu.pc, emu.ram[0x050]);

    // 2. testing load_rom + ALU + Draw + Jump
    let dummy_rom = [
        0x60, 0x0A,
        0x61, 0x05,
        0x80, 0x14,
        0xF0, 0x29,
        0xD0, 0x15,
        0x12, 0x0A,
    ];
    emu.load_rom(&dummy_rom);
    println!("RAM[0x200]: {:#04X}, RAM[0x201]: {:#04X}", emu.ram[0x200], emu.ram[0x201]);

    // 3. step through the test program
    for step_num in 1..=6 {
        emu.step();
        println!(
            "Step {} -> PC: {:#05X}, I: {:#05X}, V0: {}, V1: {}, VF: {}",
            step_num, emu.pc, emu.i, emu.v[0], emu.v[1], emu.v[0xF]
        );
    }

    // 4. verify pixels were actually drawn on display
    let lit_pixels = emu.display.iter().filter(|&&px| px).count();
    println!("Lit pixels after drawing 'F': {}", lit_pixels);
}
