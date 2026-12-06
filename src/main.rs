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

    pub fn step(&mut self) {}
}

fn main() {
    welcome();

    // testing hardware state
    let mut emu = Chip8::new();
    println!("PC: {:#X}, Font[0]: {:#X}", emu.pc, emu.ram[0x050]);

    // testing load_rom
    let dummy_rom = [0x00, 0xE0, 0x12, 0x00];
    emu.load_rom(&dummy_rom);

    println!("RAM[0x200]: {:#04X}, RAM[0x201]: {:#04X}", emu.ram[0x200], emu.ram[0x201]);
}
