use std::fmt::Display;

pub mod nmos;

#[derive(Clone, Copy)]
pub struct Bus<const MAX: u32 = 0xffff> {
    addr: u32,
    data: u32,
    write: bool,
    sync: bool,
}

impl<const MAX: u32> Bus<MAX> {
    pub fn new(addr: u16, data: u8) -> Self {
        Self {
            addr: addr as u32 & MAX,
            data: data as u32,
            write: false,
            sync: true,
        }
    }

    pub fn addr(&self) -> u16 {
        self.addr as u16
    }

    pub fn data(&self) -> u8 {
        self.data as u8
    }

    pub fn set_data(&mut self, data: u8) {
        self.data = data as u32;
    }

    pub fn rw(&self) -> bool {
        !self.write
    }

    pub fn sync(&self) -> bool {
        self.sync
    }

    fn read(&self, addr: u32) -> Bus {
        Bus {
            addr: addr & MAX,
            data: self.data,
            write: false,
            sync: false,
        }
    }

    fn fetch(&self, addr: u32) -> Bus {
        Bus {
            addr: addr & MAX,
            data: self.data,
            write: false,
            sync: true,
        }
    }

    fn write(&self, addr: u32, data: u32) -> Bus {
        Bus {
            addr: addr & MAX,
            data: data & 0xff,
            write: true,
            sync: false,
        }
    }
}

impl<const MAX: u32> Display for Bus<MAX> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {:04x} {:02x}",
            if self.sync { "S" } else { "s" },
            if self.write { "W" } else { "R" },
            self.addr,
            self.data
        )
    }
}

#[derive(Clone, Copy)]
pub struct Control {
    pub irq: bool,
    pub nmi: bool,
    pub res: bool,
    pub rdy: bool,
}

impl Control {
    pub fn new(res: bool) -> Self {
        Self {
            irq: false,
            nmi: false,
            res: res,
            rdy: true,
        }
    }
}

impl Display for Control {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}{}",
            if self.res { "R" } else { "r" },
            if self.nmi { "N" } else { "n" },
            if self.irq { "I" } else { "i" },
            if !self.rdy { "*" } else { "," },
        )
    }
}

#[derive(Clone, Copy, Default)]
pub struct Flags(pub u32);

impl Flags {
    pub fn n(&self) -> bool {
        self.0 & 0b10000000 != 0
    }

    fn set_n(&mut self, val: u32) {
        self.0 &= 0b01111111;
        self.0 |= val & 0b10000000;
    }

    pub fn v(&self) -> bool {
        self.0 & 0b01000000 != 0
    }

    fn update_v(&mut self, bit: bool) {
        if bit {
            self.0 |= 0b01000000;
        } else {
            self.0 &= 0b10111111;
        }
    }

    pub fn d(&self) -> bool {
        self.0 & 0b00001000 != 0
    }

    fn update_d(&mut self, bit: bool) {
        if bit {
            self.0 |= 0b00001000;
        } else {
            self.0 &= 0b11110111;
        }
    }

    pub fn i(&self) -> bool {
        self.0 & 0b00000100 != 0
    }

    fn update_i(&mut self, bit: bool) {
        if bit {
            self.0 |= 0b00000100;
        } else {
            self.0 &= 0b11111011;
        }
    }

    pub fn z(&self) -> bool {
        self.0 & 0b00000010 != 0
    }

    fn set_z(&mut self, val: u32) {
        if val == 0 {
            self.0 |= 0b00000010;
        } else {
            self.0 &= 0b11111101;
        }
    }

    pub fn c(&self) -> bool {
        self.0 & 0b00000001 != 0
    }

    fn update_c(&mut self, bit: bool) {
        if bit {
            self.0 |= 0b00000001;
        } else {
            self.0 &= 0b11111110;
        }
    }

    fn set_nz(&mut self, val: u32) {
        self.0 &= self.0 & 0b01111101;
        self.0 |= val & 0b10000000;
        if val == 0 {
            self.0 |= 0b00000010;
        }
    }

    fn set_from(&mut self, val: u32, mask: u32) {
        self.0 = self.0 & !mask | val & mask | 0b00110000;
    }
}

impl Display for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}--{}{}{}{}",
            if self.n() { "N" } else { "n" },
            if self.v() { "V" } else { "v" },
            if self.d() { "D" } else { "d" },
            if self.i() { "I" } else { "i" },
            if self.z() { "Z" } else { "z" },
            if self.c() { "C" } else { "c" },
        )
    }
}

#[derive(Clone, Copy)]
pub struct Init {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub flags: u8,
}

impl Default for Init {
    fn default() -> Self {
        Self {
            pc: 0,
            a: 0,
            x: 0xc0,
            y: 0,
            sp: 0x0,
            flags: 0b110,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Magic {
    pub ane_const_1: u32,
    pub ane_const_2: u32,
    pub lax_const_1: u32,
    pub lax_const_2: u32,
}

pub struct CPU {
    // The current cycle of the current instruction.
    op_cycle: u32,
    // The program counter.
    pc: u32,
    // The target for a jump.
    vector: u32,
    // The CPU flags.
    flags: Flags,
    // The accumulator.
    a: u32,
    // The X-register.
    x: u32,
    // The Y-register.
    y: u32,
    // The stack pointer.
    sp: u32,
    // The instruction register.
    op: u32,
    // True if irq was active on the previous cycle
    irq_pending: bool,
    // Records nmi transitions.
    nmi_history: u8,
    // True if nmi has crossed from inactive to active.
    nmi_pending: bool,
    // True if an interrupt should be taken.
    intg: bool,
    // The magic constant for ANE (RDY high)
    ane_const_1: u32,
    // The magic constant for ANE (RDY low)
    ane_const_2: u32,
    // The magic constant for LAX #nn (RDY high)
    lax_const_1: u32,
    // The magic constant for LAX #nn (RDY low)
    lax_const_2: u32,
}

impl Display for CPU {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let intg = if self.intg { "!" } else { "." };
        write!(
            f,
            "{} {:02x} {:04x} {:02x} {:02x} {:02x} {:02x} {} {}",
            intg, self.op, self.pc, self.a, self.x, self.y, self.sp, self.flags, self.op_cycle
        )
    }
}

impl CPU {
    pub fn new(regs: &Option<Init>, ctrl: &Control) -> Self {
        let mut cpu = Self {
            pc: 0,
            flags: Flags(0b110),
            op_cycle: 0,
            vector: 0,
            a: 0,
            x: 0xc0,
            y: 0,
            sp: 0xc0,
            op: 0,
            irq_pending: false,
            nmi_history: 0,
            nmi_pending: false,
            intg: false,
            ane_const_1: 0,
            ane_const_2: 0,
            lax_const_1: 0,
            lax_const_2: 0,
        };
        if let Some(regs) = regs {
            cpu.a = regs.a as u32;
            cpu.x = regs.x as u32;
            cpu.y = regs.y as u32;
            cpu.sp = regs.sp as u32;
            cpu.flags.set_from(regs.flags as u32, 0b11111111);
            cpu.pc = regs.pc as u32;
        }
        cpu.intg = ctrl.res;

        cpu
    }

    pub fn set_magic(&mut self, magic: &Magic) {
        self.ane_const_1 = magic.ane_const_1;
        self.ane_const_2 = magic.ane_const_2;
        self.lax_const_1 = magic.lax_const_1;
        self.lax_const_2 = magic.lax_const_2;
    }

    pub fn a(&self) -> u32 {
        self.a
    }

    pub fn x(&self) -> u32 {
        self.x
    }

    pub fn y(&self) -> u32 {
        self.y
    }

    pub fn sp(&self) -> u32 {
        self.sp
    }

    pub fn flags(&self) -> Flags {
        self.flags
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn op(&self) -> u32 {
        self.op
    }

    pub fn intg(&self) -> bool {
        self.intg
    }

    pub fn exec<F>(&mut self, bus: &mut Bus, ctrl: &mut Control, exec: F)
    where
        F: Fn(&mut CPU, &Bus, &mut Control) -> Bus,
    {
        if bus.sync {
            if self.intg {
                self.op = 0x00;
            } else {
                self.op = bus.data;
                self.pc = self.pc.wrapping_add(1);
            }
            self.op_cycle = 0;
            bus.sync = false;
        } else {
            self.op_cycle += 1;
        }

        *bus = exec(self, bus, ctrl);
    }

    fn poll_intg(&mut self, res: bool) {
        if res || self.nmi_pending || (self.irq_pending && !self.flags.i()) {
            self.intg = true;
        }
    }

    // Read from the stack.
    fn read_sp(&self, bus: &Bus) -> Bus {
        bus.read(self.sp | 0x100)
    }

    // Write to the stack.
    fn write_sp(&mut self, bus: &Bus, data: u32) -> Bus {
        bus.write(self.sp | 0x100, data)
    }
}

fn add_without_carry(a: u32, b: u32) -> u32 {
    a & 0xff00 | (a.wrapping_add(b) & 0xff)
}

// ALU operations.
impl CPU {
    fn lda(data: u32, cpu: &mut Self) {
        cpu.a = data;
        cpu.flags.set_nz(cpu.a);
    }

    fn ane(data: u32, cpu: &mut Self) {
        CPU::lda((cpu.a | cpu.ane_const_1) & cpu.x & data, cpu);
    }

    fn ldx(data: u32, cpu: &mut Self) {
        cpu.x = data;
        cpu.flags.set_nz(cpu.x);
    }

    fn lax(data: u32, cpu: &mut Self) {
        cpu.x = data;
        cpu.a = data;
        cpu.flags.set_nz(cpu.x);
    }

    fn las(data: u32, cpu: &mut Self) {
        cpu.sp &= data;
        cpu.a = cpu.sp;
        cpu.x = cpu.sp;
        cpu.flags.set_nz(cpu.a);
    }

    fn ldy(data: u32, cpu: &mut Self) {
        cpu.y = data;
        cpu.flags.set_nz(cpu.y);
    }

    fn and(data: u32, cpu: &mut Self) {
        cpu.a &= data;
        cpu.flags.set_nz(cpu.a);
    }

    fn ora(data: u32, cpu: &mut Self) {
        cpu.a |= data;
        cpu.flags.set_nz(cpu.a);
    }

    fn eor(data: u32, cpu: &mut Self) {
        cpu.a ^= data;
        cpu.flags.set_nz(cpu.a);
    }

    fn bit(data: u32, cpu: &mut Self) {
        cpu.flags.set_z(cpu.a & data);
        cpu.flags.set_from(data, 0b11000000);
    }

    fn cmp(data: u32, cpu: &mut Self) {
        cpu.flags.set_nz(cpu.a.wrapping_sub(data));
        cpu.flags.update_c(data <= cpu.a);
    }

    fn cpx(data: u32, cpu: &mut Self) {
        cpu.flags.set_nz(cpu.x.wrapping_sub(data));
        cpu.flags.update_c(data <= cpu.x);
    }

    fn cpy(data: u32, cpu: &mut Self) {
        cpu.flags.set_nz(cpu.y.wrapping_sub(data));
        cpu.flags.update_c(data <= cpu.y);
    }

    fn sbx(data: u32, cpu: &mut Self) {
        cpu.x &= cpu.a;
        cpu.flags.update_c(cpu.x >= data);
        cpu.x = cpu.x.wrapping_sub(data) & 0xff;
        cpu.flags.set_nz(cpu.x);
    }

    fn anc(data: u32, cpu: &mut Self) {
        CPU::and(data, cpu);
        cpu.flags.update_c(cpu.a & 0x80 != 0);
    }

    #[inline(always)]
    fn adc(data: u32, cpu: &mut Self) {
        if cpu.flags.d() {
            CPU::adc_dec(data, cpu);
        } else {
            CPU::adc_hex(data, cpu);
        }
    }

    fn adc_dec(data: u32, cpu: &mut Self) {
        let a = cpu.a;
        let mut sl = (a & 0x0f)
            .wrapping_add(data & 0x0f)
            .wrapping_add(cpu.flags.c() as u32);
        if sl >= 0x0a {
            sl = (sl.wrapping_add(0x06) & 0x0f).wrapping_add(0x10);
        }
        let mut sum = (a & 0xf0).wrapping_add(data & 0xf0).wrapping_add(sl);
        let v = !(a ^ data) & (data ^ sum) & 0x80;
        cpu.flags.update_v(v != 0);
        cpu.flags.set_n(sum);
        cpu.flags
            .set_z(a.wrapping_add(data).wrapping_add(cpu.flags.c() as u32) & 0xff);

        if sum >= 0xa0 {
            sum = sum.wrapping_add(0x60);
        }
        cpu.flags.update_c(sum >= 0x100);
        cpu.a = sum & 0xff;
    }

    fn adc_hex(data: u32, cpu: &mut Self) {
        let a = cpu.a;
        let sum = a.wrapping_add(data).wrapping_add(cpu.flags.c() as u32);
        let v = !(a ^ data) & (data ^ sum) & 0x80;
        cpu.flags.update_v(v != 0);
        cpu.flags.update_c(sum > 0xff);
        cpu.a = sum & 0xff;
        cpu.flags.set_nz(cpu.a);
    }

    #[inline(always)]
    fn sbc(data: u32, cpu: &mut Self) {
        if cpu.flags.d() {
            CPU::sbc_dec(data, cpu);
        } else {
            CPU::sbc_hex(data, cpu);
        }
    }

    fn sbc_dec(data: u32, cpu: &mut Self) {
        let a = cpu.a;
        let bdiff = a.wrapping_sub(data).wrapping_sub(!cpu.flags.c() as u32);
        let v = (a ^ bdiff) & (a ^ data) & 0x80;
        cpu.flags.update_v(v != 0);
        cpu.flags.set_nz(bdiff);

        let val = data as i16;
        let mut dl = (a as i16 & 0x0f)
            .wrapping_sub(val & 0x0f)
            .wrapping_sub(!cpu.flags.c() as i16);
        if dl < 0 {
            dl = (dl.wrapping_sub(0x06) & 0x0f).wrapping_sub(0x10);
        }
        let mut diff = (a as i16 & 0xf0).wrapping_sub(val & 0xf0).wrapping_add(dl);
        if diff < 0 {
            diff = diff.wrapping_sub(0x60);
        }

        cpu.flags.update_c(bdiff < 0x100);
        cpu.a = (diff as u32) & 0xff;
    }

    fn sbc_hex(data: u32, cpu: &mut Self) {
        let a = cpu.a;
        let diff = a.wrapping_sub(data).wrapping_sub(!cpu.flags.c() as u32);
        let v = (a ^ diff) & (a ^ data) & 0x80;
        cpu.flags.update_v(v != 0);
        cpu.flags.update_c(diff < 0x100);
        cpu.a = diff & 0xff;
        cpu.flags.set_nz(cpu.a);
    }

    fn arr(data: u32, cpu: &mut Self) {
        cpu.a &= data;
        let arr = (cpu.a >> 1) | ((cpu.flags.c() as u32).wrapping_shl(7));
        cpu.flags.set_nz(arr);

        if cpu.flags.d() {
            CPU::arr_dec(arr, cpu);
        } else {
            CPU::arr_hex(arr, cpu);
        }
    }

    fn arr_dec(data: u32, cpu: &mut Self) {
        let mut val = data;
        cpu.flags.update_v((val ^ cpu.a) & 0x40 != 0);
        if (cpu.a & 0x0f) >= 0x05 {
            val = (val.wrapping_add(0x06) & 0x0f) | (val & 0xf0);
        }
        cpu.flags.update_c((cpu.a & 0xf0) >= 0x50);
        if cpu.flags.c() {
            val = val.wrapping_add(0x60);
        }
        cpu.a = val & 0xff;
    }

    fn arr_hex(data: u32, cpu: &mut Self) {
        cpu.flags.update_c((data & 0x40) != 0);
        cpu.flags
            .update_v((data & 0x40) ^ ((data & 0x20).wrapping_shl(1)) != 0);
        cpu.a = data & 0xff;
    }

    fn inc(data: u32, cpu: &mut Self) -> u32 {
        let val = data.wrapping_add(1) & 0xff;
        cpu.flags.set_nz(val);
        val
    }

    fn isc(data: u32, cpu: &mut Self) -> u32 {
        let val = data.wrapping_add(1) & 0xff;
        CPU::sbc(val, cpu);
        val
    }

    fn dec(data: u32, cpu: &mut Self) -> u32 {
        let val = data.wrapping_sub(1) & 0xff;
        cpu.flags.set_nz(val);
        val
    }

    fn dcp(data: u32, cpu: &mut Self) -> u32 {
        let val = data.wrapping_sub(1) & 0xff;
        CPU::cmp(val, cpu);
        val
    }

    fn asl(data: u32, cpu: &mut Self) -> u32 {
        let val = data.wrapping_shl(1) & 0xff;
        cpu.flags.set_nz(val);
        cpu.flags.update_c(data & 0x80 != 0);
        val
    }

    fn slo(data: u32, cpu: &mut Self) -> u32 {
        let val = CPU::asl(data, cpu);
        CPU::ora(val, cpu);
        val
    }

    fn rol(data: u32, cpu: &mut Self) -> u32 {
        let val = (data.wrapping_shl(1) & 0xff) | cpu.flags.c() as u32;
        cpu.flags.set_nz(val);
        cpu.flags.update_c(data & 0x80 != 0);
        val
    }

    fn rla(data: u32, cpu: &mut Self) -> u32 {
        let val = CPU::rol(data, cpu);
        CPU::and(val, cpu);
        val
    }

    fn ror(data: u32, cpu: &mut Self) -> u32 {
        let val = (data >> 1) | (cpu.flags.c() as u32).wrapping_shl(7);
        cpu.flags.set_nz(val);
        cpu.flags.update_c(data & 0x1 != 0);
        val
    }

    fn rra(data: u32, cpu: &mut Self) -> u32 {
        let val = CPU::ror(data, cpu);
        CPU::adc(val, cpu);
        val
    }

    fn lsr(data: u32, cpu: &mut Self) -> u32 {
        let val = data >> 1;
        cpu.flags.set_nz(val);
        cpu.flags.update_c(data & 0x01 != 0);
        val
    }

    fn sre(data: u32, cpu: &mut Self) -> u32 {
        let val = CPU::lsr(data, cpu);
        CPU::eor(val, cpu);
        val
    }
}

// Cycle operations
impl CPU {
    fn peek_pc(cpu: &CPU, bus: &Bus) -> Bus {
        bus.read(cpu.pc)
    }

    fn zp_1(_: &mut CPU, bus: &Bus) -> Bus {
        bus.read(bus.data)
    }

    fn read_pc(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = bus.read(cpu.pc);
        cpu.pc = cpu.pc.wrapping_add(1);
        bus
    }

    fn dummy_write(_: &mut CPU, bus: &Bus) -> Bus {
        bus.write(bus.addr, bus.data)
    }

    fn vec_zp_x(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = add_without_carry(bus.data, cpu.x);
        bus.read(bus.data)
    }

    fn vec_zp_y(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = add_without_carry(bus.data, cpu.y);
        bus.read(bus.data)
    }

    fn ind_x_prep_vec(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector |= (bus.data).wrapping_shl(8);
        bus.read(add_without_carry(cpu.vector, cpu.x))
    }

    fn ind_x_prep_vec_extra(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector |= (bus.data).wrapping_shl(8);
        let addr = cpu.vector.wrapping_add(cpu.x);
        if addr & 0xff00 == cpu.vector & 0xff00 {
            cpu.op_cycle += 1;
        }
        bus.read(add_without_carry(cpu.vector, cpu.x))
    }

    fn ind_y_prep_vec(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector |= (bus.data).wrapping_shl(8);
        bus.read(add_without_carry(cpu.vector, cpu.y))
    }

    fn ind_y_prep_vec_extra(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector |= (bus.data).wrapping_shl(8);
        let addr = cpu.vector.wrapping_add(cpu.y);
        if addr & 0xff00 == cpu.vector & 0xff00 {
            cpu.op_cycle += 1;
        }
        bus.read(add_without_carry(cpu.vector, cpu.y))
    }

    fn get_vec_2(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = bus.data;
        let bus = bus.read(cpu.pc);
        cpu.pc = cpu.pc.wrapping_add(1);
        bus
    }

    fn read_vec(cpu: &CPU, bus: &Bus) -> Bus {
        bus.read(cpu.vector)
    }

    fn read_vec_1(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = bus.data;
        bus.read(cpu.vector)
    }

    fn read_vec_2(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = bus.read(add_without_carry(cpu.vector, 1));
        cpu.vector = bus.data;
        bus
    }

    fn follow_vec(cpu: &CPU, bus: &Bus) -> Bus {
        bus.read((bus.data).wrapping_shl(8) | cpu.vector)
    }

    fn follow_vec_x(cpu: &CPU, bus: &Bus) -> Bus {
        bus.read(cpu.vector.wrapping_add(cpu.x))
    }

    fn follow_vec_y(cpu: &CPU, bus: &Bus) -> Bus {
        bus.read(cpu.vector.wrapping_add(cpu.y))
    }

    fn empty_final(cpu: &CPU, bus: &Bus) -> Bus {
        bus.fetch(cpu.pc)
    }

    fn pop(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = cpu.read_sp(&bus);
        cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
        bus
    }

    fn pull(cpu: &CPU, bus: &Bus) -> Bus {
        cpu.read_sp(&bus)
    }

    fn sub_set_vec(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = bus.data;
        cpu.read_sp(&bus)
    }

    fn sta(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store(cpu.a, &bus)
    }

    fn stx(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store(cpu.x, &bus)
    }

    fn sty(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store(cpu.y, bus)
    }

    fn sax(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store(cpu.a & cpu.x, &bus)
    }

    fn store(src: u32, bus: &Bus) -> Bus {
        bus.write(bus.data, src)
    }

    fn sta_vec_1(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_1(cpu.a, cpu, &bus)
    }

    fn stx_vec_1(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_1(cpu.x, cpu, &bus)
    }

    fn sty_vec_1(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_1(cpu.y, cpu, &bus)
    }

    fn sax_vec_1(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_1(cpu.a & cpu.x, cpu, &bus)
    }

    #[inline(always)]
    fn store_vec_1(src: u32, cpu: &CPU, bus: &Bus) -> Bus {
        bus.write(cpu.vector, src)
    }

    fn sta_vec_2(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_2(cpu.a, cpu, &bus)
    }

    fn stx_vec_2(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_2(cpu.x, cpu, &bus)
    }

    fn sty_vec_2(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_2(cpu.y, cpu, &bus)
    }

    fn sax_vec_2(cpu: &CPU, bus: &Bus) -> Bus {
        CPU::store_vec_2(cpu.a & cpu.x, cpu, &bus)
    }

    #[inline(always)]
    fn store_vec_2(src: u32, cpu: &CPU, bus: &Bus) -> Bus {
        bus.write((bus.data).wrapping_shl(8) | cpu.vector, src)
    }

    fn sta_vec_x(cpu: &CPU, bus: &Bus) -> Bus {
        bus.write(cpu.vector.wrapping_add(cpu.x), cpu.a)
    }

    fn sta_vec_y(cpu: &CPU, bus: &Bus) -> Bus {
        bus.write(cpu.vector.wrapping_add(cpu.y), cpu.a)
    }

    fn jump(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.pc = cpu.vector;
        bus.fetch(cpu.pc)
    }

    fn jump_indirect(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
        bus.fetch(cpu.pc)
    }

    /* ALU operations */

    fn op_adc(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::adc(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_alr_a(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = CPU::lsr(cpu.a & bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_anc(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::anc(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_and(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::and(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_arr(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::arr(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_asl(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::asl(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_asl_a(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = CPU::asl(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_bit(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::bit(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_clc(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_c(false);
        bus.fetch(cpu.pc)
    }

    fn op_cld(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_d(false);
        bus.fetch(cpu.pc)
    }

    fn op_cli(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_i(false);
        bus.fetch(cpu.pc)
    }

    fn op_clv(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_v(false);
        bus.fetch(cpu.pc)
    }

    fn op_cmp(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::cmp(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_cpx(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::cpx(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_cpy(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::cpy(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_dcp(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::dcp(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_dec(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::dec(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_dex(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.x = CPU::dec(cpu.x, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_dey(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.y = CPU::dec(cpu.y, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_eor(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::eor(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_inc(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::inc(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_inx(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.x = CPU::inc(cpu.x, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_iny(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.y = CPU::inc(cpu.y, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_isc(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::isc(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_las(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::las(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_lax(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::lax(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_lax_imm(cpu: &mut CPU, bus: &Bus, rdy: bool) -> Bus {
        if !rdy {
            let val = (cpu.a | cpu.lax_const_2) & bus.data;
            cpu.a = val;
            cpu.x = val;
            cpu.op_cycle -= 1;
            *bus
        } else {
            CPU::lax((cpu.a | cpu.lax_const_1) & bus.data, cpu);
            bus.fetch(cpu.pc)
        }
    }

    fn op_lda(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::lda(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_ldx(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ldx(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_ldy(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ldy(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_lsr(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::lsr(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_lsr_a(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = CPU::lsr(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_ora(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ora(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_pha(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = cpu.write_sp(&bus, cpu.a);
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn op_pla(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = bus.data;
        cpu.flags.set_nz(cpu.a);
        bus.fetch(cpu.pc)
    }

    fn op_php(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = cpu.write_sp(&bus, cpu.flags.0 | 0b0011_0000);
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn op_plp(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.set_from(bus.data, 0b11111111);
        bus.fetch(cpu.pc)
    }

    fn op_rla(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::rla(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_rol(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::rol(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_rol_a(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = CPU::rol(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_ror(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::ror(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_ror_a(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.a = CPU::ror(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_rra(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::rra(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_sbc(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::sbc(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_sbx(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::sbx(bus.data, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_sec(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_c(true);
        bus.fetch(cpu.pc)
    }

    fn op_sed(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_d(true);
        bus.fetch(cpu.pc)
    }

    fn op_sei(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_i(true);
        bus.fetch(cpu.pc)
    }

    fn op_slo(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::slo(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_sre(cpu: &mut CPU, bus: &Bus) -> Bus {
        let data = CPU::sre(bus.data, cpu);
        bus.write(bus.addr, data)
    }

    fn op_tas(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.sp = cpu.a & cpu.x;
        bus.fetch(cpu.pc)
    }

    fn op_tax(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ldx(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_tay(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ldy(cpu.a, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_tsx(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::ldx(cpu.sp, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_txa(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::lda(cpu.x, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_txs(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.sp = cpu.x;
        bus.fetch(cpu.pc)
    }

    fn op_tya(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::lda(cpu.y, cpu);
        bus.fetch(cpu.pc)
    }

    fn op_ane(cpu: &mut CPU, bus: &Bus, rdy: bool) -> Bus {
        if !rdy {
            cpu.a = (cpu.a | cpu.ane_const_2) & cpu.x & bus.data;
            cpu.op_cycle -= 1;
            *bus
        } else {
            CPU::ane(bus.data, cpu);
            bus.fetch(cpu.pc)
        }
    }

    fn op_ahx(cpu: &CPU, bus: &Bus, rdy: bool) -> Bus {
        CPU::wacky(cpu.a & cpu.x, cpu.y, cpu, &bus, rdy)
    }

    fn op_shx(cpu: &CPU, bus: &Bus, rdy: bool) -> Bus {
        CPU::wacky(cpu.x, cpu.y, cpu, &bus, rdy)
    }

    fn op_shy(cpu: &CPU, bus: &Bus, rdy: bool) -> Bus {
        CPU::wacky(cpu.y, cpu.x, cpu, &bus, rdy)
    }

    fn wacky(data: u32, idx: u32, cpu: &CPU, bus: &Bus, rdy: bool) -> Bus {
        let hi1 = (cpu.vector >> 8).wrapping_add(1);
        let val = if !rdy { data } else { data & hi1 };
        if bus.addr != cpu.vector.wrapping_add(idx) {
            bus.write((data & hi1).wrapping_shl(8) | bus.addr & 0xff, val)
        } else {
            bus.write(bus.addr, val)
        }
    }

    /* Instruction-specific cycles */

    fn bpl(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(!cpu.flags().n(), cpu, &bus)
    }

    fn bmi(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(cpu.flags().n(), cpu, &bus)
    }

    fn bvc(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(!cpu.flags().v(), cpu, &bus)
    }

    fn bvs(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(cpu.flags().v(), cpu, &bus)
    }

    fn bcc(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(!cpu.flags().c(), cpu, &bus)
    }

    fn bcs(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(cpu.flags().c(), cpu, &bus)
    }

    fn bne(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(!cpu.flags().z(), cpu, &bus)
    }

    fn beq(cpu: &mut CPU, bus: &Bus) -> Bus {
        CPU::branch_1(cpu.flags().z(), cpu, &bus)
    }

    #[inline(always)]
    fn branch_1(take: bool, cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
        if !take {
            bus.fetch(cpu.pc)
        } else {
            bus.read(cpu.pc)
        }
    }

    fn branch_2(cpu: &mut CPU, bus: &Bus, res: bool) -> Bus {
        if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
            cpu.pc = cpu.vector;
            bus.fetch(cpu.pc)
        } else {
            cpu.poll_intg(res);
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff)
        }
    }

    fn brk_1(cpu: &mut CPU, bus: &Bus, res: bool) -> Bus {
        if !cpu.intg {
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        let bus = if res {
            cpu.read_sp(&bus)
        } else {
            // NEED &?
            cpu.write_sp(&bus, (cpu.pc >> 8) & 0xff)
        };
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn brk_2(cpu: &mut CPU, bus: &Bus, res: bool, nmi: bool) -> Bus {
        let bus = if res {
            cpu.read_sp(&bus)
        } else {
            cpu.write_sp(&bus, cpu.pc & 0xff)
        };
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;

        if res {
            cpu.vector = 0xfffc;
        } else if cpu.nmi_pending || nmi {
            // if NMI is or has become active during the interrupt sequence,
            // it will override IRQ and "hijack" BRK
            cpu.nmi_pending = false;
            cpu.vector = 0xfffa;
        } else {
            cpu.vector = 0xfffe;
        }

        bus
    }

    fn brk_3(cpu: &mut CPU, bus: &Bus, res: bool) -> Bus {
        let bus = if res {
            cpu.read_sp(&bus)
        } else if cpu.intg {
            cpu.write_sp(&bus, cpu.flags.0 & 0b1110_1111)
        } else {
            cpu.write_sp(&bus, cpu.flags.0 | 0b0011_0000)
        };
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn brk_4(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.update_i(true);
        cpu.intg = false;
        bus.read(cpu.vector)
    }

    fn brk_5(cpu: &mut CPU, bus: &Bus) -> Bus {
        let vec_lo = bus.data;
        let bus = bus.read(cpu.vector.wrapping_add(1));
        cpu.vector = vec_lo;
        // A short NMI pulse during BRK will be "lost".
        if cpu.nmi_history & 0b1 == 0b0 {
            cpu.nmi_pending = false;
        }
        bus
    }

    fn brk_6(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
        bus.fetch(cpu.pc)
    }

    fn jmp_1(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = bus.data;
        bus.read(cpu.pc)
    }

    fn jmp_ind_2(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector |= (bus.data).wrapping_shl(8);
        bus.read(cpu.vector)
    }

    fn jmp_ind_3(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = bus.read(add_without_carry(cpu.vector, 1));
        cpu.vector = bus.data;
        bus
    }

    fn jsr_2(cpu: &mut CPU, bus: &Bus) -> Bus {
        // NEED &?
        let bus = cpu.write_sp(&bus, (cpu.pc >> 8) & 0xff);
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn jsr_3(cpu: &mut CPU, bus: &Bus) -> Bus {
        let bus = cpu.write_sp(&bus, cpu.pc & 0xff);
        cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        bus
    }

    fn jam_1(_: &mut CPU, bus: &Bus) -> Bus {
        bus.read(0xffff)
    }

    fn jam_2_3(_: &mut CPU, bus: &Bus) -> Bus {
        bus.read(0xfffe)
    }

    fn jam_4(cpu: &mut CPU, bus: &Bus, res: bool) -> Bus {
        cpu.op_cycle -= 1;
        if res {
            cpu.intg = true;
            bus.fetch(0xffff)
        } else {
            bus.read(0xffff)
        }
    }

    fn rti_3(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.flags.set_from(bus.data, 0b11111111);
        let bus = cpu.read_sp(&bus);
        cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
        bus
    }

    fn rti_4(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.vector = bus.data;
        cpu.read_sp(&bus)
    }

    fn rts_4(cpu: &mut CPU, bus: &Bus) -> Bus {
        cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
        let bus = bus.read(cpu.pc);
        cpu.pc = cpu.pc.wrapping_add(1);
        bus
    }
}
