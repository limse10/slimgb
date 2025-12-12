mod bus;
mod cartridge;
mod cpu;
mod debugger;
mod input;
mod memory;
mod ppu;
mod timer;

use std::path::PathBuf;
use std::process::{Command, Stdio};

use cartridge::Cartridge;
use clap::Parser;
use cpu::Cpu;
use debugger::Debugger;
use memory::Memory;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    pub file: Option<PathBuf>,

    #[arg(short, long)]
    pub debug: bool,
}

fn main() -> Result<(), String> {
    let args = Args::parse();
    let rom_path = match args.file {
        Some(path) => path,
        None => {
            let output = Command::new("fzf")
                .current_dir("roms")
                .stdin(Stdio::inherit())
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
    println!("Successfully loaded cartridge: {}", cart.title());

    let mut memory = Memory::new(cart);
    let mut cpu = Cpu::new();

    let sdl_context = sdl2::init()?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;

    if args.debug {
        let mut debugger = Debugger::new(&sdl_context, &ttf_context)?;
        loop {
            if debugger.handle_events() {
                break;
            } // quit

            if debugger.is_run_mode() {
                for _ in 0..1000 {
                    cpu.step(&mut memory);
                }
            } else if debugger.is_step_mode() {
                if debugger.step_requested {
                    cpu.step(&mut memory);
                    debugger.step_requested = false;
                }
            }

            debugger.draw_cpu_state(&cpu);
            let pc_region = cpu.memory_around_pc(&mut memory, 16); // 16 bytes before/after PC
            debugger.draw_memory_region("PC Region", &pc_region, 420, 10);

            let interrupt_region = cpu.interrupt_memory(&mut memory); // 16 bytes before/after PC
            debugger.draw_memory_region("Interrupt Flags", &interrupt_region, 420, 160);

            let interrupt_region = cpu.timer_memory(&mut memory); // 16 bytes before/after PC
            debugger.draw_memory_region("Timer", &interrupt_region, 420, 240);
            debugger.present();
        }
    } else {
        loop {
            cpu.step(&mut memory);
        }
    }

    Ok(())
}
