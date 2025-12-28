mod apu;
mod audio;
mod bus;
mod cartridge;
mod cpu;
mod debugger;
mod display;
mod interrupts;
mod joypad;
mod mbc;
mod ppu;
mod timer;

use std::path::PathBuf;
use std::process::{Command, Stdio};

use clap::Parser;
use sdl2::keyboard::Keycode;

use audio::AudioDevice;
use bus::Bus;
use cartridge::Cartridge;
use cpu::Cpu;
use debugger::{Debugger, DebuggerMode};
use display::Display;
use joypad::Button;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    pub file: Option<PathBuf>,

    #[arg(short, long)]
    pub debug: bool,
}

const CYCLES_PER_FRAME: u32 = 70224;
const MAX_FRAMESKIP: u32 = 16;

const CPU_HZ: u32 = 4_194_304;
const SAMPLE_RATE: u32 = 44_100;
const CYCLES_PER_SAMPLE: u32 = CPU_HZ / SAMPLE_RATE;

fn main() -> Result<(), String> {
    let args = Args::parse();
    let rom_path = match args.file {
        Some(path) => path,
        None => {
            let find = Command::new("find")
                .current_dir("roms")
                .args([".", "-type", "f", "(", "-name", "*.gb", "-o", "-name", "*.gbc", ")"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("failed to run find");
            let output = Command::new("fzf")
                .stdin(find.stdout.unwrap())
                .stdout(Stdio::piped())
                .spawn()
                .expect("failed to launch fzf")
                .wait_with_output()
                .expect("failed to wait for fzf");
            if !output.status.success() {
                eprintln!("fzf cancelled or failed");
                std::process::exit(1);
            }

            let selected = String::from_utf8_lossy(&output.stdout);
            let trimmed = selected.trim();
            if trimmed.is_empty() {
                eprintln!("no file selected");
                std::process::exit(1);
            }
            PathBuf::from("roms").join(trimmed)
        }
    };

    let cart = match Cartridge::new(rom_path.to_str().unwrap()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading cartridge: {}", e);
            return Err(e);
        }
    };
    println!("Successfully loaded cartridge: {}", cart.title);

    let mut cpu = Cpu::new();
    let mut bus = Bus::new(cart);
    match bus.cart.mode {
        cartridge::GBMode::DMG => cpu.init_dmg(&mut bus),
        cartridge::GBMode::CGB => cpu.init_cgb(&mut bus),
    }

    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut cycle_accum: u32 = 0;
    let mut last = std::time::Instant::now();

    let mut debugger = Debugger::new(&sdl_context, &ttf_context)?;
    let mut display = Display::new(&sdl_context)?;
    let audio = AudioDevice::new(&sdl_context);
    let mut speed_multiplier = 1.0;

    let mut sample_timer = 0u32;

    loop {
        if handle_events(&mut event_pump, &mut bus, &mut debugger, &mut cpu, &mut speed_multiplier) {
            break;
        };

        let now = std::time::Instant::now();
        let dt = now.duration_since(last);
        last = now;

        cycle_accum += (dt.as_secs_f64() * 4_194_304.0 * speed_multiplier) as u32;

        let cycles_per_frame = if bus.is_double_speed() { CYCLES_PER_FRAME * 2 } else { CYCLES_PER_FRAME };

        let max_cycles = cycles_per_frame * MAX_FRAMESKIP;
        if cycle_accum > max_cycles {
            cycle_accum = max_cycles;
        }

        while cycle_accum >= cycles_per_frame {
            let mut ran = 0;
            while ran < cycles_per_frame {
                if args.debug {
                    if debugger.is_run_mode() {
                        let cycles = cpu.step(&mut bus);
                        ran += cycles as u32;
                    } else if debugger.is_step_mode() {
                        if debugger.step_requested {
                            let cycles = cpu.step(&mut bus);
                            debugger.step_requested = false;
                            ran += cycles as u32;
                        } else {
                            break;
                        }
                    }
                } else {
                    let cycles = cpu.step(&mut bus);
                    ran += cycles as u32;

                    sample_timer += cycles as u32;
                    while sample_timer >= CYCLES_PER_SAMPLE {
                        sample_timer -= CYCLES_PER_SAMPLE;

                        let (l, r) = bus.apu.mix();

                        let lf = (l as f32 - 128.0) / 128.0;
                        let rf = (r as f32 - 128.0) / 128.0;
                        audio.push(lf, rf);
                    }
                }
            }
            cycle_accum -= cycles_per_frame;
        }

        if args.debug {
            debugger.canvas.clear();
            debugger.draw_cpu_state(&cpu);
            debugger.draw_ppu_state(&bus.ppu, bus.oam_dma_cycles_left);
            let pc_region = cpu.memory_around_pc(&mut bus, 16);
            debugger.draw_memory_region("PC Region", &pc_region, 420, 10);

            debugger.draw_memory_region("Interrupt Flags", &bus.range(0xFF08, 1), 10, 170);
            debugger.draw_memory_region("Interrupt Enable", &bus.range(0xFFFF, 1), 10, 210);

            debugger.draw_memory_region("Timer", &bus.range(0xFF04, 4), 420, 140);
            debugger.draw_memory_region("Joypad", &bus.range(0xFF00, 4), 420, 190);

            // debugger.draw_memory_region("Ivec", &bus.range(0x01f2, 0xA0), 420, 280);
            // debugger.draw_memory_region("VRAM", &bus.range(0x9857, 0x20), 420, 380);

            debugger.present();
        }

        display.draw(&bus.ppu.frame_buf);
    }

    Ok(())
}

pub fn handle_events(event_pump: &mut sdl2::EventPump, bus: &mut Bus, debugger: &mut Debugger, cpu: &mut Cpu, speed_multiplier: &mut f64) -> bool {
    for event in event_pump.poll_iter() {
        match event {
            sdl2::event::Event::Quit { .. } => return true,
            sdl2::event::Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                if let Some(btn) = map_key(k) {
                    bus.joypad.set_button(btn, true);
                } else {
                    match k {
                        Keycode::Escape => return true,
                        Keycode::Space => {
                            debugger.mode = DebuggerMode::Step;
                            debugger.step_requested = true;
                        }
                        Keycode::C => {
                            for _ in 0..32 {
                                cpu.step(bus);
                            }
                        }
                        Keycode::R => {
                            debugger.mode = DebuggerMode::Run;
                        }
                        Keycode::P => {}
                        Keycode::NUM_1 => {
                            *speed_multiplier = 1.0;
                        }
                        Keycode::NUM_2 => {
                            *speed_multiplier = 2.0;
                        }
                        Keycode::NUM_3 => {
                            *speed_multiplier = 4.0;
                        }
                        Keycode::NUM_4 => {
                            *speed_multiplier = 8.0;
                        }
                        _ => {}
                    };
                }
            }
            sdl2::event::Event::KeyDown { keycode: Some(k), repeat: true, .. } => {
                match k {
                    Keycode::Space => {
                        debugger.mode = DebuggerMode::Step;
                        debugger.step_requested = true;
                    }
                    _ => {}
                };
            }
            sdl2::event::Event::KeyUp { keycode: Some(k), repeat: false, .. } => {
                if let Some(btn) = map_key(k) {
                    bus.joypad.set_button(btn, false);
                }
            }
            _ => {}
        }
    }
    false
}

fn map_key(key: Keycode) -> Option<Button> {
    match key {
        Keycode::Z | Keycode::A => Some(Button::A),
        Keycode::X | Keycode::B => Some(Button::B),
        Keycode::Backspace => Some(Button::Select),
        Keycode::Return => Some(Button::Start),
        Keycode::Up | Keycode::I => Some(Button::Up),
        Keycode::Down | Keycode::K => Some(Button::Down),
        Keycode::Left | Keycode::J => Some(Button::Left),
        Keycode::Right | Keycode::L => Some(Button::Right),
        _ => None,
    }
}
