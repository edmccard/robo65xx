use std::{
    collections::{HashMap, HashSet},
    env,
};

use anyhow::{Result, anyhow, bail};
use itertools::Itertools;

use robo65xx::*;

fn main() -> Result<()> {
    let mut opts = parse_args(env::args().skip(1))?;
    if !opts.fixed {
        // TODO: display menu of "built-in" scenarios
    }

    let mut system = opts.system()?;
    if opts.has_query {
        system.run_triggers(0);
        system.show();
        system.cycle += 1;
        system.steps -= 1;
    }
    for _ in 0..system.steps {
        system.step();
    }

    Ok(())
}

struct System {
    mem: [u8; 65536],
    cpu: CPU,
    bus: Bus,
    ctrl: Control,
    triggers: HashMap<u32, Vec<Trigger>>,
    steps: u32,
    cycle: u32,
    from_query: bool,
}

impl System {
    fn step(&mut self) {
        self.run_triggers(self.cycle);
        nmos::tick(&mut self.cpu, &mut self.bus, &mut self.ctrl);
        if self.bus.rw() {
            self.bus.data = self.mem[self.bus.addr as usize] as u32;
        } else {
            self.mem[self.bus.addr as usize] = self.bus.data as u8;
        }
        self.show();
        self.cycle += 1;
    }

    fn run_triggers(&mut self, cycle: u32) {
        if let Some(triggers) = self.triggers.get(&cycle) {
            for trigger in triggers {
                match trigger {
                    Trigger::Pin(Signal::Irq, assert) => {
                        self.ctrl.irq = *assert;
                    }
                    Trigger::Pin(Signal::Nmi, assert) => {
                        self.ctrl.nmi = *assert;
                    }
                    Trigger::Pin(Signal::Rdy, assert) => {
                        self.ctrl.rdy = !*assert;
                    }
                    Trigger::Dma(data) => {
                        self.bus.data = *data as u32;
                    }
                }
            }
        }
    }

    fn show(&self) {
        println!(
            "{:>4}  {:04x}  {:02x}  {}  {}  {:04x}  {:02x}  {:02x}  {:02x}  {:02x}  {}  {:02x}  {}  {}  {}  {}",
            self.cycle,
            self.bus.addr,
            self.bus.data,
            self.bus.rw() as u8,
            self.bus.sync() as u8,
            self.cpu.pc(),
            self.cpu.a(),
            self.cpu.x(),
            self.cpu.y(),
            self.cpu.sp(),
            self.cpu.flags(),
            self.cpu.op(),
            if self.from_query {
                !self.ctrl.irq as u8
            } else {
                self.ctrl.irq as u8
            },
            if self.from_query {
                !self.ctrl.nmi as u8
            } else {
                self.ctrl.nmi as u8
            },
            self.ctrl.rdy as u8,
            self.cpu.intg() as u8
        );
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Opts> {
    let mut args = args;
    let mut opts = Opts::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-mem" | "-irq" | "-nmi" | "-rdy" | "-regs" | "-dma" | "-s" => {
                if opts.has_query {
                    bail!("If present, -q must be the sole option")
                }
                opts.fixed = true;
                match arg.as_str() {
                    "-mem" => opts.add_mem(next_val(&mut args)?)?,
                    "-irq" => opts.add_signal(Signal::Irq, next_val(&mut args)?)?,
                    "-nmi" => opts.add_signal(Signal::Nmi, next_val(&mut args)?)?,
                    "-rdy" => opts.add_signal(Signal::Rdy, next_val(&mut args)?)?,
                    "-regs" => opts.add_regs(next_val(&mut args)?)?,
                    "-dma" => opts.add_dma(next_val(&mut args)?)?,
                    "-s" => opts.add_steps(next_val(&mut args)?)?,
                    _ => unreachable!(),
                }
            }
            "-q" => {
                if opts.fixed {
                    bail!("If present, -q must be the sole option")
                }
                opts = Opts::from_query(next_val(&mut args)?)?;
            }
            _ => bail!("unknown option '{}'", arg.as_str()),
        }
    }
    Ok(opts)
}

fn next_val(args: &mut impl Iterator<Item = String>) -> Result<String> {
    args.next()
        .filter(|s| !s.starts_with('-'))
        .ok_or_else(|| anyhow!("All options require a value"))
}

#[derive(Debug, Default)]
struct Opts {
    fixed: bool,
    mem: Option<Vec<(u16, Vec<u8>)>>,
    has_signals: HashSet<Signal>,
    triggers: HashMap<u32, Vec<Trigger>>,
    dma: Option<Vec<(u32, Vec<u8>)>>,
    regs: Option<Regs>,
    steps: Option<u32>,
    has_query: bool,
}

impl Opts {
    fn new() -> Self {
        Default::default()
    }

    fn from_query(arg: String) -> Result<Self> {
        let mut opts = Self {
            fixed: true,
            has_query: true,
            regs: None,
            ..Default::default()
        };
        let mut addr: Option<u16> = None;
        let mut reset: Option<u16> = None;
        let mut time: Option<u32> = None;
        for param in arg.split('&') {
            let (k, v) = param
                .split_once('=')
                .ok_or_else(|| anyhow!("malformed query parameter"))?;
            match k {
                "a" => {
                    if let Ok(val) = u16::from_str_radix(v, 16) {
                        addr = Some(val);
                    }
                }
                "d" => {
                    let Some(addr) = addr else {
                        continue;
                    };
                    let bytes = v
                        .chars()
                        .chunks(2)
                        .into_iter()
                        .map(|chunk| String::from_iter(chunk))
                        .map(|chunk| u8::from_str_radix(&chunk, 16))
                        .collect::<std::result::Result<Vec<_>, _>>();
                    if let Ok(bytes) = bytes {
                        opts.mem.get_or_insert_with(Vec::new).push((addr, bytes));
                    }
                }
                "time" => {
                    if let Ok(val) = v.parse::<u32>() {
                        time = Some(val >> 1);
                    }
                }
                "dataBus" => {
                    let Some(time) = time else {
                        continue;
                    };
                    if let Ok(val) = u8::from_str_radix(v, 16) {
                        opts.dma
                            .get_or_insert_with(Vec::new)
                            .push((time, vec![val]));
                    }
                }
                "r" => {
                    if let Ok(val) = u16::from_str_radix(v, 16) {
                        reset = Some(val);
                    }
                }
                "irq0" | "irq1" | "nmi0" | "nmi1" | "rdy0" | "rdy1" => {
                    let assert = k.ends_with("0");
                    let signal = if k.starts_with("irq") {
                        Signal::Irq
                    } else if k.starts_with("nmi") {
                        Signal::Nmi
                    } else {
                        Signal::Rdy
                    };
                    if let Ok(val) = v.parse::<u32>() {
                        // visual6502 does not apply signal changes on cycle 0
                        if val > 0 {
                            opts.triggers
                                .entry(val >> 1)
                                .or_insert_with(Vec::new)
                                .push(Trigger::Pin(signal, assert));
                        }
                    }
                }
                "steps" => {
                    if let Ok(val) = v.parse::<u32>() {
                        opts.steps = Some(val >> 1);
                    }
                }
                _ => {}
            }
        }
        let pc = if let Some(val) = reset {
            opts.mem
                .get_or_insert_with(Vec::new)
                .push((0xfffc, vec![val as u8, (val >> 8) as u8]));
            val
        } else {
            0
        };
        opts.regs = Some(Regs {
            pc: Some(pc),
            a: Some(0xaa),
            x: Some(0),
            y: Some(0),
            sp: Some(0xfd),
            p: Some(0b110),
        });
        Ok(opts)
    }

    fn add_mem(&mut self, arg: String) -> Result<()> {
        let (addr, bytes) = arg
            .split_once(':')
            .ok_or_else(|| anyhow!("-mem must be in the form AAAA:DD[,DD...]"))?;

        if addr.len() != 4 {
            bail!("-mem: address must have 4 digits")
        }
        let addr = u16::from_str_radix(addr, 16)
            .map_err(|_| anyhow!("-mem: invalid address '{}'", addr))?;

        let data = bytes
            .split(',')
            .map(|byte| {
                if byte.len() != 2 {
                    bail!("-mem: data bytes must have 2 digits")
                }
                u8::from_str_radix(byte, 16).map_err(|_| anyhow!("-mem: invalid data'{}'", byte))
            })
            .collect::<Result<Vec<_>>>()?;

        self.mem.get_or_insert_with(Vec::new).push((addr, data));
        Ok(())
    }

    fn add_regs(&mut self, arg: String) -> Result<()> {
        if self.regs.is_some() {
            bail!("-regs must only appear once");
        }

        let mut regs = Regs {
            pc: None,
            a: None,
            x: None,
            y: None,
            sp: None,
            p: None,
        };
        for reg in arg.split(',') {
            let (name, value) = reg
                .split_once(':')
                .ok_or_else(|| anyhow!("-regs must be in the form REG:VALUE[,REG:VALUE...]"))?;
            let name = name.to_ascii_uppercase();
            let parsed = match name.as_str() {
                "PC" => {
                    if value.len() != 4 {
                        bail!("-regs: PC must have 4 hex digits");
                    }
                    u16::from_str_radix(value, 16)
                        .map_err(|_| anyhow!("-regs: invalid PC value '{}'", value))?
                }
                "A" | "X" | "Y" | "SP" | "P" => {
                    if value.len() != 2 {
                        bail!("-regs: {} must have 2 hex digits", name);
                    }
                    let mut byte = u8::from_str_radix(value, 16)
                        .map_err(|_| anyhow!("-regs: invalid {} value '{}'", name, value))?;
                    if name.as_str() == "P" {
                        byte = byte | 0b00110000;
                    }
                    match name.as_str() {
                        "A" => {
                            if regs.a.replace(byte).is_some() {
                                bail!("-regs: repeated A register");
                            }
                        }
                        "X" => {
                            if regs.x.replace(byte).is_some() {
                                bail!("-regs: repeated X register");
                            }
                        }
                        "Y" => {
                            if regs.y.replace(byte).is_some() {
                                bail!("-regs: repeated Y register");
                            }
                        }
                        "SP" => {
                            if regs.sp.replace(byte).is_some() {
                                bail!("-regs: repeated SP register");
                            }
                        }
                        "P" => {
                            if regs.p.replace(byte).is_some() {
                                bail!("-regs: repeated P register");
                            }
                        }
                        _ => unreachable!(),
                    }
                    continue;
                }
                _ => bail!("-regs: unknown register '{}'", name),
            };
            if regs.pc.replace(parsed).is_some() {
                bail!("-regs: repeated PC register");
            }
        }
        self.regs = Some(regs);
        Ok(())
    }

    fn add_signal(&mut self, signal: Signal, arg: String) -> Result<()> {
        if self.has_signals.contains(&signal) {
            bail!("{} must only appear once", signal.option());
        }
        let cycles = arg
            .split(',')
            .map(|cycle| {
                cycle
                    .parse::<u32>()
                    .map_err(|_| anyhow!("{}: invalid cycle number '{}'", signal.option(), cycle))
            })
            .collect::<Result<Vec<_>>>()?;

        if !cycles.windows(2).all(|pair| pair[0] < pair[1]) {
            bail!(
                "{}: cycle numbers must be unique and in ascending order",
                signal.option()
            );
        }
        for i in 0..cycles.len() {
            let assert = i % 2 == 0;
            self.triggers
                .entry(cycles[i])
                .or_insert_with(Vec::new)
                .push(Trigger::Pin(signal, assert));
        }
        Ok(())
    }

    fn add_dma(&mut self, arg: String) -> Result<()> {
        let (cycle, values) = arg
            .split_once(':')
            .ok_or_else(|| anyhow!("-dma must be in the form CYCLE:BYTE[,BYTE...]"))?;
        let cycle = cycle
            .parse::<u32>()
            .map_err(|_| anyhow!("-dma: invalid cycle '{}'", cycle))?;
        let bytes = values
            .split(',')
            .map(|value| {
                value
                    .parse::<u8>()
                    .map_err(|_| anyhow!("-dma: invalid byte '{}'", value))
            })
            .collect::<Result<Vec<_>>>()?;

        self.dma.get_or_insert_with(Vec::new).push((cycle, bytes));
        Ok(())
    }

    fn add_steps(&mut self, arg: String) -> Result<()> {
        if self.steps.is_some() {
            bail!("-s must only appear once");
        }
        let steps = arg
            .parse::<u32>()
            .map_err(|_| anyhow!("-s: invalid value '{}'", arg))?;
        self.steps = Some(steps);
        Ok(())
    }
}

impl Opts {
    fn system(&mut self) -> Result<System> {
        let strict = !self.has_query;
        let mut mem = [0u8; 65536];
        if self.has_query {
            mem[0..24].copy_from_slice(&[
                0xa9, 0x00, 0x20, 0x10, 0x00, 0x4c, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x40, 0xe8, 0x88, 0xe6, 0x0F, 0x38, 0x69, 0x02, 0x60,
            ]);
        }
        match &self.mem {
            None => {}
            Some(m) => {
                for (a, d) in m {
                    let addr = *a as usize;
                    let overage = (addr + d.len()).saturating_sub(mem.len());
                    if strict && overage != 0 {
                        bail!("memory address out of range");
                    }
                    let data = &d[..d.len() - overage];
                    mem[addr..addr + data.len()].copy_from_slice(data);
                }
            }
        }
        let init = match &self.regs {
            None => Init {
                pc: mem[0xfffc] as u16 | (mem[0xfffd] as u16).wrapping_shl(8),
                ..Default::default()
            },
            Some(regs) => Init {
                pc: regs.pc.unwrap_or(0),
                a: regs.a.unwrap_or(0),
                x: regs.x.unwrap_or(0xc0),
                y: regs.y.unwrap_or(0),
                sp: regs.sp.unwrap_or(0),
                flags: regs.p.unwrap_or(0b110),
            },
        };
        let cpu = CPU::new(&Some(init), &Default::default());
        let bus: Bus = Bus::new(init.pc, mem[init.pc as usize]);
        let ctrl = Control::new();
        for (cycle, bytes) in self.dma.iter().flatten() {
            for (i, &byte) in bytes.iter().enumerate() {
                let offset = u32::try_from(i).map_err(|_| anyhow!("DMA cycle out of range"))?;
                let cycle = cycle
                    .checked_add(offset)
                    .ok_or_else(|| anyhow!("DMA cycle out of range"))?;
                let cycle_triggers = self.triggers.entry(cycle).or_default();
                if let Some(existing) =
                    cycle_triggers.iter_mut().find_map(|trigger| match trigger {
                        Trigger::Dma(existing) => Some(existing),
                        Trigger::Pin(_, _) => None,
                    })
                {
                    if strict && *existing != byte {
                        bail!("different DMA bytes assigned to cycle {cycle}");
                    }
                    *existing = byte;
                } else {
                    cycle_triggers.push(Trigger::Dma(byte));
                }
            }
        }
        Ok(System {
            bus,
            mem,
            cpu,
            ctrl,
            triggers: self.triggers.clone(),
            steps: self.steps.unwrap_or(0),
            cycle: 0,
            from_query: self.has_query,
        })
    }
}

#[derive(Debug)]
struct Regs {
    pc: Option<u16>,
    a: Option<u8>,
    x: Option<u8>,
    y: Option<u8>,
    sp: Option<u8>,
    p: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Signal {
    Irq,
    Nmi,
    Rdy,
}

impl Signal {
    fn option(self) -> &'static str {
        match self {
            Self::Irq => "-irq",
            Self::Nmi => "-nmi",
            Self::Rdy => "-rdy",
        }
    }
}

#[derive(Clone, Debug)]
enum Trigger {
    Pin(Signal, bool),
    Dma(u8),
}

// IRQ during INC showing the latest point at which an IRQ will affect the next instruction
// steps=50&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&irq0=15&irq1=30&a=0014&d=78

// IRQ during SEI which does take effect before the I bit is set
// steps=50&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&irq0=19&irq1=100&a=0014&d=78

// IRQ one half-cycle later during SEI which does not take effect: I has been set and masks the interrupt
// steps=50&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&irq0=20&irq1=100&a=0014&d=78

// IRQ during CLI (IRQ has no effect on following instruction, interrupt occurs on the one after that.)
// steps=50&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&irq0=3&irq1=20

// late NMI (NMI during IRQ handling, causing NMI vector to be fetched and followed.)
// steps=88&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&nmi0=25&nmi1=27&irq0=12&irq1=64&a=0014&d=78

// later NMI (NMI during IRQ handling, just prior to vector fetch, too late to usurp the IRQ, does not even interrupt the first instruction of the IRQ handler, but the second one.)
// steps=88&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&nmi0=26&irq0=12&irq1=74&a=0014&d=78

// lost NMI (NMI during IRQ handling, showing that 2.5 cycles is too short for an NMI to be serviced if it falls during this critical time of fetching the IRQ vector)
// steps=88&a=0011&d=58&a=fffe&d=2000&a=0020&d=e840&r=0010&nmi0=26&nmi1=31&irq0=12&irq1=74&a=0014&d=78

// IRQ delayed by branch.
// steps=88&a=0010&d=58e8&a=fffe&d=2000&a=0020&d=e840&r=0010&nmi0=26&nmi1=31&irq0=11&irq1=74&a=0012&d=d0fe&a=0014&d=78
