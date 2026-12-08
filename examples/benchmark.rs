use std::{
    io::Read,
    time::{Duration, Instant},
};

use robo65xx::*;

fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("6502_functional_test.bin");
    let mut file = std::fs::File::open(path).unwrap();

    let mut mem = Vec::new();
    file.read_to_end(&mut mem).unwrap();

    let mut cpu = CPU::new(
        &Some(Init {
            pc: 0x400,
            ..Default::default()
        }),
        &Default::default(),
    );
    let mut bus = Bus::new(0x400, mem[0x400]);
    let mut ctrl = Control::new();

    let now = Instant::now();
    loop {
        let prev_pc = cpu.pc();
        loop {
            nmos::tick(&mut cpu, &mut bus, &mut ctrl);
            // println!("{} {}", bus, cpu);
            if bus.rw() {
                bus.data = mem[bus.addr as usize] as u32;
            } else {
                mem[bus.addr as usize] = bus.data as u8;
            }
            if bus.sync() {
                break;
            }
        }
        if cpu.pc() == prev_pc {
            break;
        }
    }
    let now = now.elapsed();

    println!("PC: {:04x}", cpu.pc());
    println!("MHz: {}", 96241367.0 / (total_time(now) * 1000000.0));
}

fn total_time(d: Duration) -> f64 {
    d.as_secs() as f64 + d.subsec_nanos() as f64 * 1e-9
}
