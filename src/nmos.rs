#![allow(non_upper_case_globals)]

use super::*;

#[inline(always)]
pub fn exec(cpu: &mut CPU, bus: &mut Bus, ctrl: &mut Control) {
    match cpu.op as u8 {
        0x00 => CPU::brk(cpu, bus, ctrl),
        0x01 => CPU::izx_alu(CPU::ora, cpu, bus, ctrl),
        0x02 => CPU::kil(cpu, bus, ctrl),
        0x03 => CPU::izx_rmw(CPU::slo, cpu, bus, ctrl),
        0x04 => CPU::zp_alu(CPU::nop, cpu, bus, ctrl),
        0x05 => CPU::zp_alu(CPU::ora, cpu, bus, ctrl),
        0x06 => CPU::zp_rmw(CPU::asl, cpu, bus, ctrl),
        0x07 => CPU::zp_rmw(CPU::slo, cpu, bus, ctrl),
        0x08 => CPU::php(cpu, bus, ctrl),
        0x09 => CPU::imm_alu(CPU::ora, cpu, bus, ctrl),
        0x0a => CPU::implicit(|c| c.a = CPU::asl(c.a, c), cpu, bus, ctrl),
        0x0b => CPU::imm_alu(CPU::anc, cpu, bus, ctrl),
        0x0c => CPU::abs_alu(CPU::nop, cpu, bus, ctrl),
        0x0d => CPU::abs_alu(CPU::ora, cpu, bus, ctrl),
        0x0e => CPU::abs_rmw(CPU::asl, cpu, bus, ctrl),
        0x0f => CPU::abs_rmw(CPU::slo, cpu, bus, ctrl),
        0x10 => CPU::branch(!cpu.flags.n(), cpu, bus, ctrl),
        0x11 => CPU::izy_alu(CPU::ora, cpu, bus, ctrl),
        0x12 => CPU::kil(cpu, bus, ctrl),
        0x13 => CPU::izy_rmw(CPU::slo, cpu, bus, ctrl),
        0x14 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x15 => CPU::zpi_alu(cpu.x, CPU::ora, cpu, bus, ctrl),
        0x16 => CPU::zpi_rmw(cpu.x, CPU::asl, cpu, bus, ctrl),
        0x17 => CPU::zpi_rmw(cpu.x, CPU::slo, cpu, bus, ctrl),
        0x18 => CPU::implicit(|c| c.flags.update_c(false), cpu, bus, ctrl),
        0x19 => CPU::abi_alu(cpu.y, CPU::ora, cpu, bus, ctrl),
        0x1a => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0x1b => CPU::abi_rmw(cpu.y, CPU::slo, cpu, bus, ctrl),
        0x1c => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x1d => CPU::abi_alu(cpu.x, CPU::ora, cpu, bus, ctrl),
        0x1e => CPU::abi_rmw(cpu.x, CPU::asl, cpu, bus, ctrl),
        0x1f => CPU::abi_rmw(cpu.x, CPU::slo, cpu, bus, ctrl),
        0x20 => CPU::jsr(cpu, bus, ctrl),
        0x21 => CPU::izx_alu(CPU::and, cpu, bus, ctrl),
        0x22 => CPU::kil(cpu, bus, ctrl),
        0x23 => CPU::izx_rmw(CPU::rla, cpu, bus, ctrl),
        0x24 => CPU::zp_alu(CPU::bit, cpu, bus, ctrl),
        0x25 => CPU::zp_alu(CPU::and, cpu, bus, ctrl),
        0x26 => CPU::zp_rmw(CPU::rol, cpu, bus, ctrl),
        0x27 => CPU::zp_rmw(CPU::rla, cpu, bus, ctrl),
        0x28 => CPU::plp(cpu, bus, ctrl),
        0x29 => CPU::imm_alu(CPU::and, cpu, bus, ctrl),
        0x2a => CPU::implicit(|c| c.a = CPU::rol(c.a, c), cpu, bus, ctrl),
        0x2b => CPU::imm_alu(CPU::anc, cpu, bus, ctrl),
        0x2c => CPU::abs_alu(CPU::bit, cpu, bus, ctrl),
        0x2d => CPU::abs_alu(CPU::and, cpu, bus, ctrl),
        0x2e => CPU::abs_rmw(CPU::rol, cpu, bus, ctrl),
        0x2f => CPU::abs_rmw(CPU::rla, cpu, bus, ctrl),
        0x30 => CPU::branch(cpu.flags.n(), cpu, bus, ctrl),
        0x31 => CPU::izy_alu(CPU::and, cpu, bus, ctrl),
        0x32 => CPU::kil(cpu, bus, ctrl),
        0x33 => CPU::izy_rmw(CPU::rla, cpu, bus, ctrl),
        0x34 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x35 => CPU::zpi_alu(cpu.x, CPU::and, cpu, bus, ctrl),
        0x36 => CPU::zpi_rmw(cpu.x, CPU::rol, cpu, bus, ctrl),
        0x37 => CPU::zpi_rmw(cpu.x, CPU::rla, cpu, bus, ctrl),
        0x38 => CPU::implicit(|c| c.flags.update_c(true), cpu, bus, ctrl),
        0x39 => CPU::abi_alu(cpu.y, CPU::and, cpu, bus, ctrl),
        0x3a => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0x3b => CPU::abi_rmw(cpu.y, CPU::rla, cpu, bus, ctrl),
        0x3c => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x3d => CPU::abi_alu(cpu.x, CPU::and, cpu, bus, ctrl),
        0x3e => CPU::abi_rmw(cpu.x, CPU::rol, cpu, bus, ctrl),
        0x3f => CPU::abi_rmw(cpu.x, CPU::rla, cpu, bus, ctrl),
        0x40 => CPU::rti(cpu, bus, ctrl),
        0x41 => CPU::izx_alu(CPU::eor, cpu, bus, ctrl),
        0x42 => CPU::kil(cpu, bus, ctrl),
        0x43 => CPU::izx_rmw(CPU::sre, cpu, bus, ctrl),
        0x44 => CPU::zp_alu(CPU::nop, cpu, bus, ctrl),
        0x45 => CPU::zp_alu(CPU::eor, cpu, bus, ctrl),
        0x46 => CPU::zp_rmw(CPU::lsr, cpu, bus, ctrl),
        0x47 => CPU::zp_rmw(CPU::sre, cpu, bus, ctrl),
        0x48 => CPU::pha(cpu, bus, ctrl),
        0x49 => CPU::imm_alu(CPU::eor, cpu, bus, ctrl),
        0x4a => CPU::implicit(|c| c.a = CPU::lsr(c.a, c), cpu, bus, ctrl),
        0x4b => CPU::imm_alu(
            |v: u32, c: &mut CPU| c.a = CPU::lsr(c.a & v, c),
            cpu,
            bus,
            ctrl,
        ),
        0x4c => CPU::jmp(cpu, bus, ctrl),
        0x4d => CPU::abs_alu(CPU::eor, cpu, bus, ctrl),
        0x4e => CPU::abs_rmw(CPU::lsr, cpu, bus, ctrl),
        0x4f => CPU::abs_rmw(CPU::sre, cpu, bus, ctrl),
        0x50 => CPU::branch(!cpu.flags.v(), cpu, bus, ctrl),
        0x51 => CPU::izy_alu(CPU::eor, cpu, bus, ctrl),
        0x52 => CPU::kil(cpu, bus, ctrl),
        0x53 => CPU::izy_rmw(CPU::sre, cpu, bus, ctrl),
        0x54 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x55 => CPU::zpi_alu(cpu.x, CPU::eor, cpu, bus, ctrl),
        0x56 => CPU::zpi_rmw(cpu.x, CPU::lsr, cpu, bus, ctrl),
        0x57 => CPU::zpi_rmw(cpu.x, CPU::sre, cpu, bus, ctrl),
        0x58 => CPU::implicit(|c| c.flags.update_i(false), cpu, bus, ctrl),
        0x59 => CPU::abi_alu(cpu.y, CPU::eor, cpu, bus, ctrl),
        0x5a => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0x5b => CPU::abi_rmw(cpu.y, CPU::sre, cpu, bus, ctrl),
        0x5c => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x5d => CPU::abi_alu(cpu.x, CPU::eor, cpu, bus, ctrl),
        0x5e => CPU::abi_rmw(cpu.x, CPU::lsr, cpu, bus, ctrl),
        0x5f => CPU::abi_rmw(cpu.x, CPU::sre, cpu, bus, ctrl),
        0x60 => CPU::rts(cpu, bus, ctrl),
        0x61 => CPU::izx_alu(CPU::adc, cpu, bus, ctrl),
        0x62 => CPU::kil(cpu, bus, ctrl),
        0x63 => CPU::izx_rmw(CPU::rra, cpu, bus, ctrl),
        0x64 => CPU::zp_alu(CPU::nop, cpu, bus, ctrl),
        0x65 => CPU::zp_alu(CPU::adc, cpu, bus, ctrl),
        0x66 => CPU::zp_rmw(CPU::ror, cpu, bus, ctrl),
        0x67 => CPU::zp_rmw(CPU::rra, cpu, bus, ctrl),
        0x68 => CPU::pla(cpu, bus, ctrl),
        0x69 => CPU::imm_alu(CPU::adc, cpu, bus, ctrl),
        0x6a => CPU::implicit(|c| c.a = CPU::ror(c.a, c), cpu, bus, ctrl),
        0x6b => CPU::imm_alu(CPU::arr, cpu, bus, ctrl),
        0x6c => CPU::jmp_ind(cpu, bus, ctrl),
        0x6d => CPU::abs_alu(CPU::adc, cpu, bus, ctrl),
        0x6e => CPU::abs_rmw(CPU::ror, cpu, bus, ctrl),
        0x6f => CPU::abs_rmw(CPU::rra, cpu, bus, ctrl),
        0x70 => CPU::branch(cpu.flags.v(), cpu, bus, ctrl),
        0x71 => CPU::izy_alu(CPU::adc, cpu, bus, ctrl),
        0x72 => CPU::kil(cpu, bus, ctrl),
        0x73 => CPU::izy_rmw(CPU::rra, cpu, bus, ctrl),
        0x74 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x75 => CPU::zpi_alu(cpu.x, CPU::adc, cpu, bus, ctrl),
        0x76 => CPU::zpi_rmw(cpu.x, CPU::ror, cpu, bus, ctrl),
        0x77 => CPU::zpi_rmw(cpu.x, CPU::rra, cpu, bus, ctrl),
        0x78 => CPU::implicit(|c| c.flags.update_i(true), cpu, bus, ctrl),
        0x79 => CPU::abi_alu(cpu.y, CPU::adc, cpu, bus, ctrl),
        0x7a => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0x7b => CPU::abi_rmw(cpu.y, CPU::rra, cpu, bus, ctrl),
        0x7c => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0x7d => CPU::abi_alu(cpu.x, CPU::adc, cpu, bus, ctrl),
        0x7e => CPU::abi_rmw(cpu.x, CPU::ror, cpu, bus, ctrl),
        0x7f => CPU::abi_rmw(cpu.x, CPU::rra, cpu, bus, ctrl),
        0x80 => CPU::imm_alu(CPU::nop, cpu, bus, ctrl),
        0x81 => CPU::izx_store(cpu.a, cpu, bus, ctrl),
        0x82 => CPU::imm_alu(CPU::nop, cpu, bus, ctrl),
        0x83 => CPU::izx_store(cpu.a & cpu.x, cpu, bus, ctrl),
        0x84 => CPU::zp_store(cpu.y, cpu, bus, ctrl),
        0x85 => CPU::zp_store(cpu.a, cpu, bus, ctrl),
        0x86 => CPU::zp_store(cpu.x, cpu, bus, ctrl),
        0x87 => CPU::zp_store(cpu.a & cpu.x, cpu, bus, ctrl),
        0x88 => CPU::implicit(|c| c.y = CPU::dec(c.y, c), cpu, bus, ctrl),
        0x89 => CPU::imm_alu(CPU::nop, cpu, bus, ctrl),
        0x8a => CPU::implicit(|c| CPU::lda(c.x, c), cpu, bus, ctrl),
        0x8b => CPU::imm_alu(CPU::xaa, cpu, bus, ctrl),
        0x8c => CPU::abs_store(cpu.y, cpu, bus, ctrl),
        0x8d => CPU::abs_store(cpu.a, cpu, bus, ctrl),
        0x8e => CPU::abs_store(cpu.x, cpu, bus, ctrl),
        0x8f => CPU::abs_store(cpu.a & cpu.x, cpu, bus, ctrl),
        0x90 => CPU::branch(!cpu.flags.c(), cpu, bus, ctrl),
        0x91 => CPU::izy_store(cpu.a, cpu, bus, ctrl),
        0x92 => CPU::kil(cpu, bus, ctrl),
        0x93 => CPU::ahx_izy(cpu, bus, ctrl),
        0x94 => CPU::zpi_store(cpu.x, cpu.y, cpu, bus, ctrl),
        0x95 => CPU::zpi_store(cpu.x, cpu.a, cpu, bus, ctrl),
        0x96 => CPU::zpi_store(cpu.y, cpu.x, cpu, bus, ctrl),
        0x97 => CPU::zpi_store(cpu.y, cpu.a & cpu.x, cpu, bus, ctrl),
        0x98 => CPU::implicit(|c| CPU::lda(c.y, c), cpu, bus, ctrl),
        0x99 => CPU::abi_store(cpu.y, cpu.a, cpu, bus, ctrl),
        0x9a => CPU::implicit(|c| c.sp = c.x, cpu, bus, ctrl),
        0x9b => CPU::tas(cpu, bus, ctrl),
        0x9c => CPU::shy(cpu, bus, ctrl),
        0x9d => CPU::abi_store(cpu.x, cpu.a, cpu, bus, ctrl),
        0x9e => CPU::shx(cpu, bus, ctrl),
        0x9f => CPU::ahx_abi(cpu, bus, ctrl),
        0xa0 => CPU::imm_alu(CPU::ldy, cpu, bus, ctrl),
        0xa1 => CPU::izx_alu(CPU::lda, cpu, bus, ctrl),
        0xa2 => CPU::imm_alu(CPU::ldx, cpu, bus, ctrl),
        0xa3 => CPU::izx_alu(CPU::lax, cpu, bus, ctrl),
        0xa4 => CPU::zp_alu(CPU::ldy, cpu, bus, ctrl),
        0xa5 => CPU::zp_alu(CPU::lda, cpu, bus, ctrl),
        0xa6 => CPU::zp_alu(CPU::ldx, cpu, bus, ctrl),
        0xa7 => CPU::zp_alu(CPU::lax, cpu, bus, ctrl),
        0xa8 => CPU::implicit(|c| CPU::ldy(c.a, c), cpu, bus, ctrl),
        0xa9 => CPU::imm_alu(CPU::lda, cpu, bus, ctrl),
        0xaa => CPU::implicit(|c| CPU::ldx(c.a, c), cpu, bus, ctrl),
        0xab => CPU::imm_alu(
            |v: u32, c: &mut CPU| CPU::lax((c.a | 0xee) & v, c),
            cpu,
            bus,
            ctrl,
        ),
        0xac => CPU::abs_alu(CPU::ldy, cpu, bus, ctrl),
        0xad => CPU::abs_alu(CPU::lda, cpu, bus, ctrl),
        0xae => CPU::abs_alu(CPU::ldx, cpu, bus, ctrl),
        0xaf => CPU::abs_alu(CPU::lax, cpu, bus, ctrl),
        0xb0 => CPU::branch(cpu.flags.c(), cpu, bus, ctrl),
        0xb1 => CPU::izy_alu(CPU::lda, cpu, bus, ctrl),
        0xb2 => CPU::kil(cpu, bus, ctrl),
        0xb3 => CPU::izy_alu(CPU::lax, cpu, bus, ctrl),
        0xb4 => CPU::zpi_alu(cpu.x, CPU::ldy, cpu, bus, ctrl),
        0xb5 => CPU::zpi_alu(cpu.x, CPU::lda, cpu, bus, ctrl),
        0xb6 => CPU::zpi_alu(cpu.y, CPU::ldx, cpu, bus, ctrl),
        0xb7 => CPU::zpi_alu(cpu.y, CPU::lax, cpu, bus, ctrl),
        0xb8 => CPU::implicit(|c| c.flags.update_v(false), cpu, bus, ctrl),
        0xb9 => CPU::abi_alu(cpu.y, CPU::lda, cpu, bus, ctrl),
        0xba => CPU::implicit(|c| CPU::ldx(c.sp, c), cpu, bus, ctrl),
        0xbb => CPU::abi_alu(cpu.y, CPU::las, cpu, bus, ctrl),
        0xbc => CPU::abi_alu(cpu.x, CPU::ldy, cpu, bus, ctrl),
        0xbd => CPU::abi_alu(cpu.x, CPU::lda, cpu, bus, ctrl),
        0xbe => CPU::abi_alu(cpu.y, CPU::ldx, cpu, bus, ctrl),
        0xbf => CPU::abi_alu(cpu.y, CPU::lax, cpu, bus, ctrl),
        0xc0 => CPU::imm_alu(CPU::cpy, cpu, bus, ctrl),
        0xc1 => CPU::izx_alu(CPU::cmp, cpu, bus, ctrl),
        0xc2 => CPU::imm_alu(CPU::nop, cpu, bus, ctrl),
        0xc3 => CPU::izx_rmw(CPU::dcp, cpu, bus, ctrl),
        0xc4 => CPU::zp_alu(CPU::cpy, cpu, bus, ctrl),
        0xc5 => CPU::zp_alu(CPU::cmp, cpu, bus, ctrl),
        0xc6 => CPU::zp_rmw(CPU::dec, cpu, bus, ctrl),
        0xc7 => CPU::zp_rmw(CPU::dcp, cpu, bus, ctrl),
        0xc8 => CPU::implicit(|c| c.y = CPU::inc(c.y, c), cpu, bus, ctrl),
        0xc9 => CPU::imm_alu(CPU::cmp, cpu, bus, ctrl),
        0xca => CPU::implicit(|c| c.x = CPU::dec(c.x, c), cpu, bus, ctrl),
        0xcb => CPU::imm_alu(CPU::sbx, cpu, bus, ctrl),
        0xcc => CPU::abs_alu(CPU::cpy, cpu, bus, ctrl),
        0xcd => CPU::abs_alu(CPU::cmp, cpu, bus, ctrl),
        0xce => CPU::abs_rmw(CPU::dec, cpu, bus, ctrl),
        0xcf => CPU::abs_rmw(CPU::dcp, cpu, bus, ctrl),
        0xd0 => CPU::branch(!cpu.flags.z(), cpu, bus, ctrl),
        0xd1 => CPU::izy_alu(CPU::cmp, cpu, bus, ctrl),
        0xd2 => CPU::kil(cpu, bus, ctrl),
        0xd3 => CPU::izy_rmw(CPU::dcp, cpu, bus, ctrl),
        0xd4 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0xd5 => CPU::zpi_alu(cpu.x, CPU::cmp, cpu, bus, ctrl),
        0xd6 => CPU::zpi_rmw(cpu.x, CPU::dec, cpu, bus, ctrl),
        0xd7 => CPU::zpi_rmw(cpu.x, CPU::dcp, cpu, bus, ctrl),
        0xd8 => CPU::implicit(|c| c.flags.update_d(false), cpu, bus, ctrl),
        0xd9 => CPU::abi_alu(cpu.y, CPU::cmp, cpu, bus, ctrl),
        0xda => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0xdb => CPU::abi_rmw(cpu.y, CPU::dcp, cpu, bus, ctrl),
        0xdc => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0xdd => CPU::abi_alu(cpu.x, CPU::cmp, cpu, bus, ctrl),
        0xde => CPU::abi_rmw(cpu.x, CPU::dec, cpu, bus, ctrl),
        0xdf => CPU::abi_rmw(cpu.x, CPU::dcp, cpu, bus, ctrl),
        0xe0 => CPU::imm_alu(CPU::cpx, cpu, bus, ctrl),
        0xe1 => CPU::izx_alu(CPU::sbc, cpu, bus, ctrl),
        0xe2 => CPU::imm_alu(CPU::nop, cpu, bus, ctrl),
        0xe3 => CPU::izx_rmw(CPU::isc, cpu, bus, ctrl),
        0xe4 => CPU::zp_alu(CPU::cpx, cpu, bus, ctrl),
        0xe5 => CPU::zp_alu(CPU::sbc, cpu, bus, ctrl),
        0xe6 => CPU::zp_rmw(CPU::inc, cpu, bus, ctrl),
        0xe7 => CPU::zp_rmw(CPU::isc, cpu, bus, ctrl),
        0xe8 => CPU::implicit(|c| c.x = CPU::inc(c.x, c), cpu, bus, ctrl),
        0xe9 => CPU::imm_alu(CPU::sbc, cpu, bus, ctrl),
        0xea => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0xeb => CPU::imm_alu(CPU::sbc, cpu, bus, ctrl),
        0xec => CPU::abs_alu(CPU::cpx, cpu, bus, ctrl),
        0xed => CPU::abs_alu(CPU::sbc, cpu, bus, ctrl),
        0xee => CPU::abs_rmw(CPU::inc, cpu, bus, ctrl),
        0xef => CPU::abs_rmw(CPU::isc, cpu, bus, ctrl),
        0xf0 => CPU::branch(cpu.flags.z(), cpu, bus, ctrl),
        0xf1 => CPU::izy_alu(CPU::sbc, cpu, bus, ctrl),
        0xf2 => CPU::kil(cpu, bus, ctrl),
        0xf3 => CPU::izy_rmw(CPU::isc, cpu, bus, ctrl),
        0xf4 => CPU::zpi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0xf5 => CPU::zpi_alu(cpu.x, CPU::sbc, cpu, bus, ctrl),
        0xf6 => CPU::zpi_rmw(cpu.x, CPU::inc, cpu, bus, ctrl),
        0xf7 => CPU::zpi_rmw(cpu.x, CPU::isc, cpu, bus, ctrl),
        0xf8 => CPU::implicit(|c| c.flags.update_d(true), cpu, bus, ctrl),
        0xf9 => CPU::abi_alu(cpu.y, CPU::sbc, cpu, bus, ctrl),
        0xfa => CPU::implicit(|_| {}, cpu, bus, ctrl),
        0xfb => CPU::abi_rmw(cpu.y, CPU::isc, cpu, bus, ctrl),
        0xfc => CPU::abi_alu(cpu.x, CPU::nop, cpu, bus, ctrl),
        0xfd => CPU::abi_alu(cpu.x, CPU::sbc, cpu, bus, ctrl),
        0xfe => CPU::abi_rmw(cpu.x, CPU::inc, cpu, bus, ctrl),
        0xff => CPU::abi_rmw(cpu.x, CPU::isc, cpu, bus, ctrl),
    }
}

const OP_00_0: u32 = 0;
const OP_00_1: u32 = 1;
const OP_00_2: u32 = 2;
const OP_00_3: u32 = 3;
const OP_00_4: u32 = 4;
const OP_00_5: u32 = 5;
const OP_00_6: u32 = 6;
const OP_00_7: u32 = 7;
const OP_01_0: u32 = 8;
const OP_01_1: u32 = 9;
const OP_01_2: u32 = 10;
const OP_01_3: u32 = 11;
const OP_01_4: u32 = 12;
const OP_01_5: u32 = 13;
const OP_01_6: u32 = 14;
const OP_01_7: u32 = 15;
const OP_02_0: u32 = 16;
const OP_02_1: u32 = 17;
const OP_02_2: u32 = 18;
const OP_02_3: u32 = 19;
const OP_02_4: u32 = 20;
const OP_02_5: u32 = 21;
const OP_02_6: u32 = 22;
const OP_02_7: u32 = 23;
const OP_03_0: u32 = 24;
const OP_03_1: u32 = 25;
const OP_03_2: u32 = 26;
const OP_03_3: u32 = 27;
const OP_03_4: u32 = 28;
const OP_03_5: u32 = 29;
const OP_03_6: u32 = 30;
const OP_03_7: u32 = 31;
const OP_04_0: u32 = 32;
const OP_04_1: u32 = 33;
const OP_04_2: u32 = 34;
const OP_04_3: u32 = 35;
const OP_04_4: u32 = 36;
const OP_04_5: u32 = 37;
const OP_04_6: u32 = 38;
const OP_04_7: u32 = 39;
const OP_05_0: u32 = 40;
const OP_05_1: u32 = 41;
const OP_05_2: u32 = 42;
const OP_05_3: u32 = 43;
const OP_05_4: u32 = 44;
const OP_05_5: u32 = 45;
const OP_05_6: u32 = 46;
const OP_05_7: u32 = 47;
const OP_06_0: u32 = 48;
const OP_06_1: u32 = 49;
const OP_06_2: u32 = 50;
const OP_06_3: u32 = 51;
const OP_06_4: u32 = 52;
const OP_06_5: u32 = 53;
const OP_06_6: u32 = 54;
const OP_06_7: u32 = 55;
const OP_07_0: u32 = 56;
const OP_07_1: u32 = 57;
const OP_07_2: u32 = 58;
const OP_07_3: u32 = 59;
const OP_07_4: u32 = 60;
const OP_07_5: u32 = 61;
const OP_07_6: u32 = 62;
const OP_07_7: u32 = 63;
const OP_08_0: u32 = 64;
const OP_08_1: u32 = 65;
const OP_08_2: u32 = 66;
const OP_08_3: u32 = 67;
const OP_08_4: u32 = 68;
const OP_08_5: u32 = 69;
const OP_08_6: u32 = 70;
const OP_08_7: u32 = 71;
const OP_09_0: u32 = 72;
const OP_09_1: u32 = 73;
const OP_09_2: u32 = 74;
const OP_09_3: u32 = 75;
const OP_09_4: u32 = 76;
const OP_09_5: u32 = 77;
const OP_09_6: u32 = 78;
const OP_09_7: u32 = 79;
const OP_0a_0: u32 = 80;
const OP_0a_1: u32 = 81;
const OP_0a_2: u32 = 82;
const OP_0a_3: u32 = 83;
const OP_0a_4: u32 = 84;
const OP_0a_5: u32 = 85;
const OP_0a_6: u32 = 86;
const OP_0a_7: u32 = 87;
const OP_0b_0: u32 = 88;
const OP_0b_1: u32 = 89;
const OP_0b_2: u32 = 90;
const OP_0b_3: u32 = 91;
const OP_0b_4: u32 = 92;
const OP_0b_5: u32 = 93;
const OP_0b_6: u32 = 94;
const OP_0b_7: u32 = 95;
const OP_0c_0: u32 = 96;
const OP_0c_1: u32 = 97;
const OP_0c_2: u32 = 98;
const OP_0c_3: u32 = 99;
const OP_0c_4: u32 = 100;
const OP_0c_5: u32 = 101;
const OP_0c_6: u32 = 102;
const OP_0c_7: u32 = 103;
const OP_0d_0: u32 = 104;
const OP_0d_1: u32 = 105;
const OP_0d_2: u32 = 106;
const OP_0d_3: u32 = 107;
const OP_0d_4: u32 = 108;
const OP_0d_5: u32 = 109;
const OP_0d_6: u32 = 110;
const OP_0d_7: u32 = 111;
const OP_0e_0: u32 = 112;
const OP_0e_1: u32 = 113;
const OP_0e_2: u32 = 114;
const OP_0e_3: u32 = 115;
const OP_0e_4: u32 = 116;
const OP_0e_5: u32 = 117;
const OP_0e_6: u32 = 118;
const OP_0e_7: u32 = 119;
const OP_0f_0: u32 = 120;
const OP_0f_1: u32 = 121;
const OP_0f_2: u32 = 122;
const OP_0f_3: u32 = 123;
const OP_0f_4: u32 = 124;
const OP_0f_5: u32 = 125;
const OP_0f_6: u32 = 126;
const OP_0f_7: u32 = 127;
const OP_10_0: u32 = 128;
const OP_10_1: u32 = 129;
const OP_10_2: u32 = 130;
const OP_10_3: u32 = 131;
const OP_10_4: u32 = 132;
const OP_10_5: u32 = 133;
const OP_10_6: u32 = 134;
const OP_10_7: u32 = 135;
const OP_11_0: u32 = 136;
const OP_11_1: u32 = 137;
const OP_11_2: u32 = 138;
const OP_11_3: u32 = 139;
const OP_11_4: u32 = 140;
const OP_11_5: u32 = 141;
const OP_11_6: u32 = 142;
const OP_11_7: u32 = 143;
const OP_12_0: u32 = 144;
const OP_12_1: u32 = 145;
const OP_12_2: u32 = 146;
const OP_12_3: u32 = 147;
const OP_12_4: u32 = 148;
const OP_12_5: u32 = 149;
const OP_12_6: u32 = 150;
const OP_12_7: u32 = 151;
const OP_13_0: u32 = 152;
const OP_13_1: u32 = 153;
const OP_13_2: u32 = 154;
const OP_13_3: u32 = 155;
const OP_13_4: u32 = 156;
const OP_13_5: u32 = 157;
const OP_13_6: u32 = 158;
const OP_13_7: u32 = 159;
const OP_14_0: u32 = 160;
const OP_14_1: u32 = 161;
const OP_14_2: u32 = 162;
const OP_14_3: u32 = 163;
const OP_14_4: u32 = 164;
const OP_14_5: u32 = 165;
const OP_14_6: u32 = 166;
const OP_14_7: u32 = 167;
const OP_15_0: u32 = 168;
const OP_15_1: u32 = 169;
const OP_15_2: u32 = 170;
const OP_15_3: u32 = 171;
const OP_15_4: u32 = 172;
const OP_15_5: u32 = 173;
const OP_15_6: u32 = 174;
const OP_15_7: u32 = 175;
const OP_16_0: u32 = 176;
const OP_16_1: u32 = 177;
const OP_16_2: u32 = 178;
const OP_16_3: u32 = 179;
const OP_16_4: u32 = 180;
const OP_16_5: u32 = 181;
const OP_16_6: u32 = 182;
const OP_16_7: u32 = 183;
const OP_17_0: u32 = 184;
const OP_17_1: u32 = 185;
const OP_17_2: u32 = 186;
const OP_17_3: u32 = 187;
const OP_17_4: u32 = 188;
const OP_17_5: u32 = 189;
const OP_17_6: u32 = 190;
const OP_17_7: u32 = 191;
const OP_18_0: u32 = 192;
const OP_18_1: u32 = 193;
const OP_18_2: u32 = 194;
const OP_18_3: u32 = 195;
const OP_18_4: u32 = 196;
const OP_18_5: u32 = 197;
const OP_18_6: u32 = 198;
const OP_18_7: u32 = 199;
const OP_19_0: u32 = 200;
const OP_19_1: u32 = 201;
const OP_19_2: u32 = 202;
const OP_19_3: u32 = 203;
const OP_19_4: u32 = 204;
const OP_19_5: u32 = 205;
const OP_19_6: u32 = 206;
const OP_19_7: u32 = 207;
const OP_1a_0: u32 = 208;
const OP_1a_1: u32 = 209;
const OP_1a_2: u32 = 210;
const OP_1a_3: u32 = 211;
const OP_1a_4: u32 = 212;
const OP_1a_5: u32 = 213;
const OP_1a_6: u32 = 214;
const OP_1a_7: u32 = 215;
const OP_1b_0: u32 = 216;
const OP_1b_1: u32 = 217;
const OP_1b_2: u32 = 218;
const OP_1b_3: u32 = 219;
const OP_1b_4: u32 = 220;
const OP_1b_5: u32 = 221;
const OP_1b_6: u32 = 222;
const OP_1b_7: u32 = 223;
const OP_1c_0: u32 = 224;
const OP_1c_1: u32 = 225;
const OP_1c_2: u32 = 226;
const OP_1c_3: u32 = 227;
const OP_1c_4: u32 = 228;
const OP_1c_5: u32 = 229;
const OP_1c_6: u32 = 230;
const OP_1c_7: u32 = 231;
const OP_1d_0: u32 = 232;
const OP_1d_1: u32 = 233;
const OP_1d_2: u32 = 234;
const OP_1d_3: u32 = 235;
const OP_1d_4: u32 = 236;
const OP_1d_5: u32 = 237;
const OP_1d_6: u32 = 238;
const OP_1d_7: u32 = 239;
const OP_1e_0: u32 = 240;
const OP_1e_1: u32 = 241;
const OP_1e_2: u32 = 242;
const OP_1e_3: u32 = 243;
const OP_1e_4: u32 = 244;
const OP_1e_5: u32 = 245;
const OP_1e_6: u32 = 246;
const OP_1e_7: u32 = 247;
const OP_1f_0: u32 = 248;
const OP_1f_1: u32 = 249;
const OP_1f_2: u32 = 250;
const OP_1f_3: u32 = 251;
const OP_1f_4: u32 = 252;
const OP_1f_5: u32 = 253;
const OP_1f_6: u32 = 254;
const OP_1f_7: u32 = 255;
const OP_20_0: u32 = 256;
const OP_20_1: u32 = 257;
const OP_20_2: u32 = 258;
const OP_20_3: u32 = 259;
const OP_20_4: u32 = 260;
const OP_20_5: u32 = 261;
const OP_20_6: u32 = 262;
const OP_20_7: u32 = 263;
const OP_21_0: u32 = 264;
const OP_21_1: u32 = 265;
const OP_21_2: u32 = 266;
const OP_21_3: u32 = 267;
const OP_21_4: u32 = 268;
const OP_21_5: u32 = 269;
const OP_21_6: u32 = 270;
const OP_21_7: u32 = 271;
const OP_22_0: u32 = 272;
const OP_22_1: u32 = 273;
const OP_22_2: u32 = 274;
const OP_22_3: u32 = 275;
const OP_22_4: u32 = 276;
const OP_22_5: u32 = 277;
const OP_22_6: u32 = 278;
const OP_22_7: u32 = 279;
const OP_23_0: u32 = 280;
const OP_23_1: u32 = 281;
const OP_23_2: u32 = 282;
const OP_23_3: u32 = 283;
const OP_23_4: u32 = 284;
const OP_23_5: u32 = 285;
const OP_23_6: u32 = 286;
const OP_23_7: u32 = 287;
const OP_24_0: u32 = 288;
const OP_24_1: u32 = 289;
const OP_24_2: u32 = 290;
const OP_24_3: u32 = 291;
const OP_24_4: u32 = 292;
const OP_24_5: u32 = 293;
const OP_24_6: u32 = 294;
const OP_24_7: u32 = 295;
const OP_25_0: u32 = 296;
const OP_25_1: u32 = 297;
const OP_25_2: u32 = 298;
const OP_25_3: u32 = 299;
const OP_25_4: u32 = 300;
const OP_25_5: u32 = 301;
const OP_25_6: u32 = 302;
const OP_25_7: u32 = 303;
const OP_26_0: u32 = 304;
const OP_26_1: u32 = 305;
const OP_26_2: u32 = 306;
const OP_26_3: u32 = 307;
const OP_26_4: u32 = 308;
const OP_26_5: u32 = 309;
const OP_26_6: u32 = 310;
const OP_26_7: u32 = 311;
const OP_27_0: u32 = 312;
const OP_27_1: u32 = 313;
const OP_27_2: u32 = 314;
const OP_27_3: u32 = 315;
const OP_27_4: u32 = 316;
const OP_27_5: u32 = 317;
const OP_27_6: u32 = 318;
const OP_27_7: u32 = 319;
const OP_28_0: u32 = 320;
const OP_28_1: u32 = 321;
const OP_28_2: u32 = 322;
const OP_28_3: u32 = 323;
const OP_28_4: u32 = 324;
const OP_28_5: u32 = 325;
const OP_28_6: u32 = 326;
const OP_28_7: u32 = 327;
const OP_29_0: u32 = 328;
const OP_29_1: u32 = 329;
const OP_29_2: u32 = 330;
const OP_29_3: u32 = 331;
const OP_29_4: u32 = 332;
const OP_29_5: u32 = 333;
const OP_29_6: u32 = 334;
const OP_29_7: u32 = 335;
const OP_2a_0: u32 = 336;
const OP_2a_1: u32 = 337;
const OP_2a_2: u32 = 338;
const OP_2a_3: u32 = 339;
const OP_2a_4: u32 = 340;
const OP_2a_5: u32 = 341;
const OP_2a_6: u32 = 342;
const OP_2a_7: u32 = 343;
const OP_2b_0: u32 = 344;
const OP_2b_1: u32 = 345;
const OP_2b_2: u32 = 346;
const OP_2b_3: u32 = 347;
const OP_2b_4: u32 = 348;
const OP_2b_5: u32 = 349;
const OP_2b_6: u32 = 350;
const OP_2b_7: u32 = 351;
const OP_2c_0: u32 = 352;
const OP_2c_1: u32 = 353;
const OP_2c_2: u32 = 354;
const OP_2c_3: u32 = 355;
const OP_2c_4: u32 = 356;
const OP_2c_5: u32 = 357;
const OP_2c_6: u32 = 358;
const OP_2c_7: u32 = 359;
const OP_2d_0: u32 = 360;
const OP_2d_1: u32 = 361;
const OP_2d_2: u32 = 362;
const OP_2d_3: u32 = 363;
const OP_2d_4: u32 = 364;
const OP_2d_5: u32 = 365;
const OP_2d_6: u32 = 366;
const OP_2d_7: u32 = 367;
const OP_2e_0: u32 = 368;
const OP_2e_1: u32 = 369;
const OP_2e_2: u32 = 370;
const OP_2e_3: u32 = 371;
const OP_2e_4: u32 = 372;
const OP_2e_5: u32 = 373;
const OP_2e_6: u32 = 374;
const OP_2e_7: u32 = 375;
const OP_2f_0: u32 = 376;
const OP_2f_1: u32 = 377;
const OP_2f_2: u32 = 378;
const OP_2f_3: u32 = 379;
const OP_2f_4: u32 = 380;
const OP_2f_5: u32 = 381;
const OP_2f_6: u32 = 382;
const OP_2f_7: u32 = 383;
const OP_30_0: u32 = 384;
const OP_30_1: u32 = 385;
const OP_30_2: u32 = 386;
const OP_30_3: u32 = 387;
const OP_30_4: u32 = 388;
const OP_30_5: u32 = 389;
const OP_30_6: u32 = 390;
const OP_30_7: u32 = 391;
const OP_31_0: u32 = 392;
const OP_31_1: u32 = 393;
const OP_31_2: u32 = 394;
const OP_31_3: u32 = 395;
const OP_31_4: u32 = 396;
const OP_31_5: u32 = 397;
const OP_31_6: u32 = 398;
const OP_31_7: u32 = 399;
const OP_32_0: u32 = 400;
const OP_32_1: u32 = 401;
const OP_32_2: u32 = 402;
const OP_32_3: u32 = 403;
const OP_32_4: u32 = 404;
const OP_32_5: u32 = 405;
const OP_32_6: u32 = 406;
const OP_32_7: u32 = 407;
const OP_33_0: u32 = 408;
const OP_33_1: u32 = 409;
const OP_33_2: u32 = 410;
const OP_33_3: u32 = 411;
const OP_33_4: u32 = 412;
const OP_33_5: u32 = 413;
const OP_33_6: u32 = 414;
const OP_33_7: u32 = 415;
const OP_34_0: u32 = 416;
const OP_34_1: u32 = 417;
const OP_34_2: u32 = 418;
const OP_34_3: u32 = 419;
const OP_34_4: u32 = 420;
const OP_34_5: u32 = 421;
const OP_34_6: u32 = 422;
const OP_34_7: u32 = 423;
const OP_35_0: u32 = 424;
const OP_35_1: u32 = 425;
const OP_35_2: u32 = 426;
const OP_35_3: u32 = 427;
const OP_35_4: u32 = 428;
const OP_35_5: u32 = 429;
const OP_35_6: u32 = 430;
const OP_35_7: u32 = 431;
const OP_36_0: u32 = 432;
const OP_36_1: u32 = 433;
const OP_36_2: u32 = 434;
const OP_36_3: u32 = 435;
const OP_36_4: u32 = 436;
const OP_36_5: u32 = 437;
const OP_36_6: u32 = 438;
const OP_36_7: u32 = 439;
const OP_37_0: u32 = 440;
const OP_37_1: u32 = 441;
const OP_37_2: u32 = 442;
const OP_37_3: u32 = 443;
const OP_37_4: u32 = 444;
const OP_37_5: u32 = 445;
const OP_37_6: u32 = 446;
const OP_37_7: u32 = 447;
const OP_38_0: u32 = 448;
const OP_38_1: u32 = 449;
const OP_38_2: u32 = 450;
const OP_38_3: u32 = 451;
const OP_38_4: u32 = 452;
const OP_38_5: u32 = 453;
const OP_38_6: u32 = 454;
const OP_38_7: u32 = 455;
const OP_39_0: u32 = 456;
const OP_39_1: u32 = 457;
const OP_39_2: u32 = 458;
const OP_39_3: u32 = 459;
const OP_39_4: u32 = 460;
const OP_39_5: u32 = 461;
const OP_39_6: u32 = 462;
const OP_39_7: u32 = 463;
const OP_3a_0: u32 = 464;
const OP_3a_1: u32 = 465;
const OP_3a_2: u32 = 466;
const OP_3a_3: u32 = 467;
const OP_3a_4: u32 = 468;
const OP_3a_5: u32 = 469;
const OP_3a_6: u32 = 470;
const OP_3a_7: u32 = 471;
const OP_3b_0: u32 = 472;
const OP_3b_1: u32 = 473;
const OP_3b_2: u32 = 474;
const OP_3b_3: u32 = 475;
const OP_3b_4: u32 = 476;
const OP_3b_5: u32 = 477;
const OP_3b_6: u32 = 478;
const OP_3b_7: u32 = 479;
const OP_3c_0: u32 = 480;
const OP_3c_1: u32 = 481;
const OP_3c_2: u32 = 482;
const OP_3c_3: u32 = 483;
const OP_3c_4: u32 = 484;
const OP_3c_5: u32 = 485;
const OP_3c_6: u32 = 486;
const OP_3c_7: u32 = 487;
const OP_3d_0: u32 = 488;
const OP_3d_1: u32 = 489;
const OP_3d_2: u32 = 490;
const OP_3d_3: u32 = 491;
const OP_3d_4: u32 = 492;
const OP_3d_5: u32 = 493;
const OP_3d_6: u32 = 494;
const OP_3d_7: u32 = 495;
const OP_3e_0: u32 = 496;
const OP_3e_1: u32 = 497;
const OP_3e_2: u32 = 498;
const OP_3e_3: u32 = 499;
const OP_3e_4: u32 = 500;
const OP_3e_5: u32 = 501;
const OP_3e_6: u32 = 502;
const OP_3e_7: u32 = 503;
const OP_3f_0: u32 = 504;
const OP_3f_1: u32 = 505;
const OP_3f_2: u32 = 506;
const OP_3f_3: u32 = 507;
const OP_3f_4: u32 = 508;
const OP_3f_5: u32 = 509;
const OP_3f_6: u32 = 510;
const OP_3f_7: u32 = 511;
const OP_40_0: u32 = 512;
const OP_40_1: u32 = 513;
const OP_40_2: u32 = 514;
const OP_40_3: u32 = 515;
const OP_40_4: u32 = 516;
const OP_40_5: u32 = 517;
const OP_40_6: u32 = 518;
const OP_40_7: u32 = 519;
const OP_41_0: u32 = 520;
const OP_41_1: u32 = 521;
const OP_41_2: u32 = 522;
const OP_41_3: u32 = 523;
const OP_41_4: u32 = 524;
const OP_41_5: u32 = 525;
const OP_41_6: u32 = 526;
const OP_41_7: u32 = 527;
const OP_42_0: u32 = 528;
const OP_42_1: u32 = 529;
const OP_42_2: u32 = 530;
const OP_42_3: u32 = 531;
const OP_42_4: u32 = 532;
const OP_42_5: u32 = 533;
const OP_42_6: u32 = 534;
const OP_42_7: u32 = 535;
const OP_43_0: u32 = 536;
const OP_43_1: u32 = 537;
const OP_43_2: u32 = 538;
const OP_43_3: u32 = 539;
const OP_43_4: u32 = 540;
const OP_43_5: u32 = 541;
const OP_43_6: u32 = 542;
const OP_43_7: u32 = 543;
const OP_44_0: u32 = 544;
const OP_44_1: u32 = 545;
const OP_44_2: u32 = 546;
const OP_44_3: u32 = 547;
const OP_44_4: u32 = 548;
const OP_44_5: u32 = 549;
const OP_44_6: u32 = 550;
const OP_44_7: u32 = 551;
const OP_45_0: u32 = 552;
const OP_45_1: u32 = 553;
const OP_45_2: u32 = 554;
const OP_45_3: u32 = 555;
const OP_45_4: u32 = 556;
const OP_45_5: u32 = 557;
const OP_45_6: u32 = 558;
const OP_45_7: u32 = 559;
const OP_46_0: u32 = 560;
const OP_46_1: u32 = 561;
const OP_46_2: u32 = 562;
const OP_46_3: u32 = 563;
const OP_46_4: u32 = 564;
const OP_46_5: u32 = 565;
const OP_46_6: u32 = 566;
const OP_46_7: u32 = 567;
const OP_47_0: u32 = 568;
const OP_47_1: u32 = 569;
const OP_47_2: u32 = 570;
const OP_47_3: u32 = 571;
const OP_47_4: u32 = 572;
const OP_47_5: u32 = 573;
const OP_47_6: u32 = 574;
const OP_47_7: u32 = 575;
const OP_48_0: u32 = 576;
const OP_48_1: u32 = 577;
const OP_48_2: u32 = 578;
const OP_48_3: u32 = 579;
const OP_48_4: u32 = 580;
const OP_48_5: u32 = 581;
const OP_48_6: u32 = 582;
const OP_48_7: u32 = 583;
const OP_49_0: u32 = 584;
const OP_49_1: u32 = 585;
const OP_49_2: u32 = 586;
const OP_49_3: u32 = 587;
const OP_49_4: u32 = 588;
const OP_49_5: u32 = 589;
const OP_49_6: u32 = 590;
const OP_49_7: u32 = 591;
const OP_4a_0: u32 = 592;
const OP_4a_1: u32 = 593;
const OP_4a_2: u32 = 594;
const OP_4a_3: u32 = 595;
const OP_4a_4: u32 = 596;
const OP_4a_5: u32 = 597;
const OP_4a_6: u32 = 598;
const OP_4a_7: u32 = 599;
const OP_4b_0: u32 = 600;
const OP_4b_1: u32 = 601;
const OP_4b_2: u32 = 602;
const OP_4b_3: u32 = 603;
const OP_4b_4: u32 = 604;
const OP_4b_5: u32 = 605;
const OP_4b_6: u32 = 606;
const OP_4b_7: u32 = 607;
const OP_4c_0: u32 = 608;
const OP_4c_1: u32 = 609;
const OP_4c_2: u32 = 610;
const OP_4c_3: u32 = 611;
const OP_4c_4: u32 = 612;
const OP_4c_5: u32 = 613;
const OP_4c_6: u32 = 614;
const OP_4c_7: u32 = 615;
const OP_4d_0: u32 = 616;
const OP_4d_1: u32 = 617;
const OP_4d_2: u32 = 618;
const OP_4d_3: u32 = 619;
const OP_4d_4: u32 = 620;
const OP_4d_5: u32 = 621;
const OP_4d_6: u32 = 622;
const OP_4d_7: u32 = 623;
const OP_4e_0: u32 = 624;
const OP_4e_1: u32 = 625;
const OP_4e_2: u32 = 626;
const OP_4e_3: u32 = 627;
const OP_4e_4: u32 = 628;
const OP_4e_5: u32 = 629;
const OP_4e_6: u32 = 630;
const OP_4e_7: u32 = 631;
const OP_4f_0: u32 = 632;
const OP_4f_1: u32 = 633;
const OP_4f_2: u32 = 634;
const OP_4f_3: u32 = 635;
const OP_4f_4: u32 = 636;
const OP_4f_5: u32 = 637;
const OP_4f_6: u32 = 638;
const OP_4f_7: u32 = 639;
const OP_50_0: u32 = 640;
const OP_50_1: u32 = 641;
const OP_50_2: u32 = 642;
const OP_50_3: u32 = 643;
const OP_50_4: u32 = 644;
const OP_50_5: u32 = 645;
const OP_50_6: u32 = 646;
const OP_50_7: u32 = 647;
const OP_51_0: u32 = 648;
const OP_51_1: u32 = 649;
const OP_51_2: u32 = 650;
const OP_51_3: u32 = 651;
const OP_51_4: u32 = 652;
const OP_51_5: u32 = 653;
const OP_51_6: u32 = 654;
const OP_51_7: u32 = 655;
const OP_52_0: u32 = 656;
const OP_52_1: u32 = 657;
const OP_52_2: u32 = 658;
const OP_52_3: u32 = 659;
const OP_52_4: u32 = 660;
const OP_52_5: u32 = 661;
const OP_52_6: u32 = 662;
const OP_52_7: u32 = 663;
const OP_53_0: u32 = 664;
const OP_53_1: u32 = 665;
const OP_53_2: u32 = 666;
const OP_53_3: u32 = 667;
const OP_53_4: u32 = 668;
const OP_53_5: u32 = 669;
const OP_53_6: u32 = 670;
const OP_53_7: u32 = 671;
const OP_54_0: u32 = 672;
const OP_54_1: u32 = 673;
const OP_54_2: u32 = 674;
const OP_54_3: u32 = 675;
const OP_54_4: u32 = 676;
const OP_54_5: u32 = 677;
const OP_54_6: u32 = 678;
const OP_54_7: u32 = 679;
const OP_55_0: u32 = 680;
const OP_55_1: u32 = 681;
const OP_55_2: u32 = 682;
const OP_55_3: u32 = 683;
const OP_55_4: u32 = 684;
const OP_55_5: u32 = 685;
const OP_55_6: u32 = 686;
const OP_55_7: u32 = 687;
const OP_56_0: u32 = 688;
const OP_56_1: u32 = 689;
const OP_56_2: u32 = 690;
const OP_56_3: u32 = 691;
const OP_56_4: u32 = 692;
const OP_56_5: u32 = 693;
const OP_56_6: u32 = 694;
const OP_56_7: u32 = 695;
const OP_57_0: u32 = 696;
const OP_57_1: u32 = 697;
const OP_57_2: u32 = 698;
const OP_57_3: u32 = 699;
const OP_57_4: u32 = 700;
const OP_57_5: u32 = 701;
const OP_57_6: u32 = 702;
const OP_57_7: u32 = 703;
const OP_58_0: u32 = 704;
const OP_58_1: u32 = 705;
const OP_58_2: u32 = 706;
const OP_58_3: u32 = 707;
const OP_58_4: u32 = 708;
const OP_58_5: u32 = 709;
const OP_58_6: u32 = 710;
const OP_58_7: u32 = 711;
const OP_59_0: u32 = 712;
const OP_59_1: u32 = 713;
const OP_59_2: u32 = 714;
const OP_59_3: u32 = 715;
const OP_59_4: u32 = 716;
const OP_59_5: u32 = 717;
const OP_59_6: u32 = 718;
const OP_59_7: u32 = 719;
const OP_5a_0: u32 = 720;
const OP_5a_1: u32 = 721;
const OP_5a_2: u32 = 722;
const OP_5a_3: u32 = 723;
const OP_5a_4: u32 = 724;
const OP_5a_5: u32 = 725;
const OP_5a_6: u32 = 726;
const OP_5a_7: u32 = 727;
const OP_5b_0: u32 = 728;
const OP_5b_1: u32 = 729;
const OP_5b_2: u32 = 730;
const OP_5b_3: u32 = 731;
const OP_5b_4: u32 = 732;
const OP_5b_5: u32 = 733;
const OP_5b_6: u32 = 734;
const OP_5b_7: u32 = 735;
const OP_5c_0: u32 = 736;
const OP_5c_1: u32 = 737;
const OP_5c_2: u32 = 738;
const OP_5c_3: u32 = 739;
const OP_5c_4: u32 = 740;
const OP_5c_5: u32 = 741;
const OP_5c_6: u32 = 742;
const OP_5c_7: u32 = 743;
const OP_5d_0: u32 = 744;
const OP_5d_1: u32 = 745;
const OP_5d_2: u32 = 746;
const OP_5d_3: u32 = 747;
const OP_5d_4: u32 = 748;
const OP_5d_5: u32 = 749;
const OP_5d_6: u32 = 750;
const OP_5d_7: u32 = 751;
const OP_5e_0: u32 = 752;
const OP_5e_1: u32 = 753;
const OP_5e_2: u32 = 754;
const OP_5e_3: u32 = 755;
const OP_5e_4: u32 = 756;
const OP_5e_5: u32 = 757;
const OP_5e_6: u32 = 758;
const OP_5e_7: u32 = 759;
const OP_5f_0: u32 = 760;
const OP_5f_1: u32 = 761;
const OP_5f_2: u32 = 762;
const OP_5f_3: u32 = 763;
const OP_5f_4: u32 = 764;
const OP_5f_5: u32 = 765;
const OP_5f_6: u32 = 766;
const OP_5f_7: u32 = 767;
const OP_60_0: u32 = 768;
const OP_60_1: u32 = 769;
const OP_60_2: u32 = 770;
const OP_60_3: u32 = 771;
const OP_60_4: u32 = 772;
const OP_60_5: u32 = 773;
const OP_60_6: u32 = 774;
const OP_60_7: u32 = 775;
const OP_61_0: u32 = 776;
const OP_61_1: u32 = 777;
const OP_61_2: u32 = 778;
const OP_61_3: u32 = 779;
const OP_61_4: u32 = 780;
const OP_61_5: u32 = 781;
const OP_61_6: u32 = 782;
const OP_61_7: u32 = 783;
const OP_62_0: u32 = 784;
const OP_62_1: u32 = 785;
const OP_62_2: u32 = 786;
const OP_62_3: u32 = 787;
const OP_62_4: u32 = 788;
const OP_62_5: u32 = 789;
const OP_62_6: u32 = 790;
const OP_62_7: u32 = 791;
const OP_63_0: u32 = 792;
const OP_63_1: u32 = 793;
const OP_63_2: u32 = 794;
const OP_63_3: u32 = 795;
const OP_63_4: u32 = 796;
const OP_63_5: u32 = 797;
const OP_63_6: u32 = 798;
const OP_63_7: u32 = 799;
const OP_64_0: u32 = 800;
const OP_64_1: u32 = 801;
const OP_64_2: u32 = 802;
const OP_64_3: u32 = 803;
const OP_64_4: u32 = 804;
const OP_64_5: u32 = 805;
const OP_64_6: u32 = 806;
const OP_64_7: u32 = 807;
const OP_65_0: u32 = 808;
const OP_65_1: u32 = 809;
const OP_65_2: u32 = 810;
const OP_65_3: u32 = 811;
const OP_65_4: u32 = 812;
const OP_65_5: u32 = 813;
const OP_65_6: u32 = 814;
const OP_65_7: u32 = 815;
const OP_66_0: u32 = 816;
const OP_66_1: u32 = 817;
const OP_66_2: u32 = 818;
const OP_66_3: u32 = 819;
const OP_66_4: u32 = 820;
const OP_66_5: u32 = 821;
const OP_66_6: u32 = 822;
const OP_66_7: u32 = 823;
const OP_67_0: u32 = 824;
const OP_67_1: u32 = 825;
const OP_67_2: u32 = 826;
const OP_67_3: u32 = 827;
const OP_67_4: u32 = 828;
const OP_67_5: u32 = 829;
const OP_67_6: u32 = 830;
const OP_67_7: u32 = 831;
const OP_68_0: u32 = 832;
const OP_68_1: u32 = 833;
const OP_68_2: u32 = 834;
const OP_68_3: u32 = 835;
const OP_68_4: u32 = 836;
const OP_68_5: u32 = 837;
const OP_68_6: u32 = 838;
const OP_68_7: u32 = 839;
const OP_69_0: u32 = 840;
const OP_69_1: u32 = 841;
const OP_69_2: u32 = 842;
const OP_69_3: u32 = 843;
const OP_69_4: u32 = 844;
const OP_69_5: u32 = 845;
const OP_69_6: u32 = 846;
const OP_69_7: u32 = 847;
const OP_6a_0: u32 = 848;
const OP_6a_1: u32 = 849;
const OP_6a_2: u32 = 850;
const OP_6a_3: u32 = 851;
const OP_6a_4: u32 = 852;
const OP_6a_5: u32 = 853;
const OP_6a_6: u32 = 854;
const OP_6a_7: u32 = 855;
const OP_6b_0: u32 = 856;
const OP_6b_1: u32 = 857;
const OP_6b_2: u32 = 858;
const OP_6b_3: u32 = 859;
const OP_6b_4: u32 = 860;
const OP_6b_5: u32 = 861;
const OP_6b_6: u32 = 862;
const OP_6b_7: u32 = 863;
const OP_6c_0: u32 = 864;
const OP_6c_1: u32 = 865;
const OP_6c_2: u32 = 866;
const OP_6c_3: u32 = 867;
const OP_6c_4: u32 = 868;
const OP_6c_5: u32 = 869;
const OP_6c_6: u32 = 870;
const OP_6c_7: u32 = 871;
const OP_6d_0: u32 = 872;
const OP_6d_1: u32 = 873;
const OP_6d_2: u32 = 874;
const OP_6d_3: u32 = 875;
const OP_6d_4: u32 = 876;
const OP_6d_5: u32 = 877;
const OP_6d_6: u32 = 878;
const OP_6d_7: u32 = 879;
const OP_6e_0: u32 = 880;
const OP_6e_1: u32 = 881;
const OP_6e_2: u32 = 882;
const OP_6e_3: u32 = 883;
const OP_6e_4: u32 = 884;
const OP_6e_5: u32 = 885;
const OP_6e_6: u32 = 886;
const OP_6e_7: u32 = 887;
const OP_6f_0: u32 = 888;
const OP_6f_1: u32 = 889;
const OP_6f_2: u32 = 890;
const OP_6f_3: u32 = 891;
const OP_6f_4: u32 = 892;
const OP_6f_5: u32 = 893;
const OP_6f_6: u32 = 894;
const OP_6f_7: u32 = 895;
const OP_70_0: u32 = 896;
const OP_70_1: u32 = 897;
const OP_70_2: u32 = 898;
const OP_70_3: u32 = 899;
const OP_70_4: u32 = 900;
const OP_70_5: u32 = 901;
const OP_70_6: u32 = 902;
const OP_70_7: u32 = 903;
const OP_71_0: u32 = 904;
const OP_71_1: u32 = 905;
const OP_71_2: u32 = 906;
const OP_71_3: u32 = 907;
const OP_71_4: u32 = 908;
const OP_71_5: u32 = 909;
const OP_71_6: u32 = 910;
const OP_71_7: u32 = 911;
const OP_72_0: u32 = 912;
const OP_72_1: u32 = 913;
const OP_72_2: u32 = 914;
const OP_72_3: u32 = 915;
const OP_72_4: u32 = 916;
const OP_72_5: u32 = 917;
const OP_72_6: u32 = 918;
const OP_72_7: u32 = 919;
const OP_73_0: u32 = 920;
const OP_73_1: u32 = 921;
const OP_73_2: u32 = 922;
const OP_73_3: u32 = 923;
const OP_73_4: u32 = 924;
const OP_73_5: u32 = 925;
const OP_73_6: u32 = 926;
const OP_73_7: u32 = 927;
const OP_74_0: u32 = 928;
const OP_74_1: u32 = 929;
const OP_74_2: u32 = 930;
const OP_74_3: u32 = 931;
const OP_74_4: u32 = 932;
const OP_74_5: u32 = 933;
const OP_74_6: u32 = 934;
const OP_74_7: u32 = 935;
const OP_75_0: u32 = 936;
const OP_75_1: u32 = 937;
const OP_75_2: u32 = 938;
const OP_75_3: u32 = 939;
const OP_75_4: u32 = 940;
const OP_75_5: u32 = 941;
const OP_75_6: u32 = 942;
const OP_75_7: u32 = 943;
const OP_76_0: u32 = 944;
const OP_76_1: u32 = 945;
const OP_76_2: u32 = 946;
const OP_76_3: u32 = 947;
const OP_76_4: u32 = 948;
const OP_76_5: u32 = 949;
const OP_76_6: u32 = 950;
const OP_76_7: u32 = 951;
const OP_77_0: u32 = 952;
const OP_77_1: u32 = 953;
const OP_77_2: u32 = 954;
const OP_77_3: u32 = 955;
const OP_77_4: u32 = 956;
const OP_77_5: u32 = 957;
const OP_77_6: u32 = 958;
const OP_77_7: u32 = 959;
const OP_78_0: u32 = 960;
const OP_78_1: u32 = 961;
const OP_78_2: u32 = 962;
const OP_78_3: u32 = 963;
const OP_78_4: u32 = 964;
const OP_78_5: u32 = 965;
const OP_78_6: u32 = 966;
const OP_78_7: u32 = 967;
const OP_79_0: u32 = 968;
const OP_79_1: u32 = 969;
const OP_79_2: u32 = 970;
const OP_79_3: u32 = 971;
const OP_79_4: u32 = 972;
const OP_79_5: u32 = 973;
const OP_79_6: u32 = 974;
const OP_79_7: u32 = 975;
const OP_7a_0: u32 = 976;
const OP_7a_1: u32 = 977;
const OP_7a_2: u32 = 978;
const OP_7a_3: u32 = 979;
const OP_7a_4: u32 = 980;
const OP_7a_5: u32 = 981;
const OP_7a_6: u32 = 982;
const OP_7a_7: u32 = 983;
const OP_7b_0: u32 = 984;
const OP_7b_1: u32 = 985;
const OP_7b_2: u32 = 986;
const OP_7b_3: u32 = 987;
const OP_7b_4: u32 = 988;
const OP_7b_5: u32 = 989;
const OP_7b_6: u32 = 990;
const OP_7b_7: u32 = 991;
const OP_7c_0: u32 = 992;
const OP_7c_1: u32 = 993;
const OP_7c_2: u32 = 994;
const OP_7c_3: u32 = 995;
const OP_7c_4: u32 = 996;
const OP_7c_5: u32 = 997;
const OP_7c_6: u32 = 998;
const OP_7c_7: u32 = 999;
const OP_7d_0: u32 = 1000;
const OP_7d_1: u32 = 1001;
const OP_7d_2: u32 = 1002;
const OP_7d_3: u32 = 1003;
const OP_7d_4: u32 = 1004;
const OP_7d_5: u32 = 1005;
const OP_7d_6: u32 = 1006;
const OP_7d_7: u32 = 1007;
const OP_7e_0: u32 = 1008;
const OP_7e_1: u32 = 1009;
const OP_7e_2: u32 = 1010;
const OP_7e_3: u32 = 1011;
const OP_7e_4: u32 = 1012;
const OP_7e_5: u32 = 1013;
const OP_7e_6: u32 = 1014;
const OP_7e_7: u32 = 1015;
const OP_7f_0: u32 = 1016;
const OP_7f_1: u32 = 1017;
const OP_7f_2: u32 = 1018;
const OP_7f_3: u32 = 1019;
const OP_7f_4: u32 = 1020;
const OP_7f_5: u32 = 1021;
const OP_7f_6: u32 = 1022;
const OP_7f_7: u32 = 1023;
const OP_80_0: u32 = 1024;
const OP_80_1: u32 = 1025;
const OP_80_2: u32 = 1026;
const OP_80_3: u32 = 1027;
const OP_80_4: u32 = 1028;
const OP_80_5: u32 = 1029;
const OP_80_6: u32 = 1030;
const OP_80_7: u32 = 1031;
const OP_81_0: u32 = 1032;
const OP_81_1: u32 = 1033;
const OP_81_2: u32 = 1034;
const OP_81_3: u32 = 1035;
const OP_81_4: u32 = 1036;
const OP_81_5: u32 = 1037;
const OP_81_6: u32 = 1038;
const OP_81_7: u32 = 1039;
const OP_82_0: u32 = 1040;
const OP_82_1: u32 = 1041;
const OP_82_2: u32 = 1042;
const OP_82_3: u32 = 1043;
const OP_82_4: u32 = 1044;
const OP_82_5: u32 = 1045;
const OP_82_6: u32 = 1046;
const OP_82_7: u32 = 1047;
const OP_83_0: u32 = 1048;
const OP_83_1: u32 = 1049;
const OP_83_2: u32 = 1050;
const OP_83_3: u32 = 1051;
const OP_83_4: u32 = 1052;
const OP_83_5: u32 = 1053;
const OP_83_6: u32 = 1054;
const OP_83_7: u32 = 1055;
const OP_84_0: u32 = 1056;
const OP_84_1: u32 = 1057;
const OP_84_2: u32 = 1058;
const OP_84_3: u32 = 1059;
const OP_84_4: u32 = 1060;
const OP_84_5: u32 = 1061;
const OP_84_6: u32 = 1062;
const OP_84_7: u32 = 1063;
const OP_85_0: u32 = 1064;
const OP_85_1: u32 = 1065;
const OP_85_2: u32 = 1066;
const OP_85_3: u32 = 1067;
const OP_85_4: u32 = 1068;
const OP_85_5: u32 = 1069;
const OP_85_6: u32 = 1070;
const OP_85_7: u32 = 1071;
const OP_86_0: u32 = 1072;
const OP_86_1: u32 = 1073;
const OP_86_2: u32 = 1074;
const OP_86_3: u32 = 1075;
const OP_86_4: u32 = 1076;
const OP_86_5: u32 = 1077;
const OP_86_6: u32 = 1078;
const OP_86_7: u32 = 1079;
const OP_87_0: u32 = 1080;
const OP_87_1: u32 = 1081;
const OP_87_2: u32 = 1082;
const OP_87_3: u32 = 1083;
const OP_87_4: u32 = 1084;
const OP_87_5: u32 = 1085;
const OP_87_6: u32 = 1086;
const OP_87_7: u32 = 1087;
const OP_88_0: u32 = 1088;
const OP_88_1: u32 = 1089;
const OP_88_2: u32 = 1090;
const OP_88_3: u32 = 1091;
const OP_88_4: u32 = 1092;
const OP_88_5: u32 = 1093;
const OP_88_6: u32 = 1094;
const OP_88_7: u32 = 1095;
const OP_89_0: u32 = 1096;
const OP_89_1: u32 = 1097;
const OP_89_2: u32 = 1098;
const OP_89_3: u32 = 1099;
const OP_89_4: u32 = 1100;
const OP_89_5: u32 = 1101;
const OP_89_6: u32 = 1102;
const OP_89_7: u32 = 1103;
const OP_8a_0: u32 = 1104;
const OP_8a_1: u32 = 1105;
const OP_8a_2: u32 = 1106;
const OP_8a_3: u32 = 1107;
const OP_8a_4: u32 = 1108;
const OP_8a_5: u32 = 1109;
const OP_8a_6: u32 = 1110;
const OP_8a_7: u32 = 1111;
const OP_8b_0: u32 = 1112;
const OP_8b_1: u32 = 1113;
const OP_8b_2: u32 = 1114;
const OP_8b_3: u32 = 1115;
const OP_8b_4: u32 = 1116;
const OP_8b_5: u32 = 1117;
const OP_8b_6: u32 = 1118;
const OP_8b_7: u32 = 1119;
const OP_8c_0: u32 = 1120;
const OP_8c_1: u32 = 1121;
const OP_8c_2: u32 = 1122;
const OP_8c_3: u32 = 1123;
const OP_8c_4: u32 = 1124;
const OP_8c_5: u32 = 1125;
const OP_8c_6: u32 = 1126;
const OP_8c_7: u32 = 1127;
const OP_8d_0: u32 = 1128;
const OP_8d_1: u32 = 1129;
const OP_8d_2: u32 = 1130;
const OP_8d_3: u32 = 1131;
const OP_8d_4: u32 = 1132;
const OP_8d_5: u32 = 1133;
const OP_8d_6: u32 = 1134;
const OP_8d_7: u32 = 1135;
const OP_8e_0: u32 = 1136;
const OP_8e_1: u32 = 1137;
const OP_8e_2: u32 = 1138;
const OP_8e_3: u32 = 1139;
const OP_8e_4: u32 = 1140;
const OP_8e_5: u32 = 1141;
const OP_8e_6: u32 = 1142;
const OP_8e_7: u32 = 1143;
const OP_8f_0: u32 = 1144;
const OP_8f_1: u32 = 1145;
const OP_8f_2: u32 = 1146;
const OP_8f_3: u32 = 1147;
const OP_8f_4: u32 = 1148;
const OP_8f_5: u32 = 1149;
const OP_8f_6: u32 = 1150;
const OP_8f_7: u32 = 1151;
const OP_90_0: u32 = 1152;
const OP_90_1: u32 = 1153;
const OP_90_2: u32 = 1154;
const OP_90_3: u32 = 1155;
const OP_90_4: u32 = 1156;
const OP_90_5: u32 = 1157;
const OP_90_6: u32 = 1158;
const OP_90_7: u32 = 1159;
const OP_91_0: u32 = 1160;
const OP_91_1: u32 = 1161;
const OP_91_2: u32 = 1162;
const OP_91_3: u32 = 1163;
const OP_91_4: u32 = 1164;
const OP_91_5: u32 = 1165;
const OP_91_6: u32 = 1166;
const OP_91_7: u32 = 1167;
const OP_92_0: u32 = 1168;
const OP_92_1: u32 = 1169;
const OP_92_2: u32 = 1170;
const OP_92_3: u32 = 1171;
const OP_92_4: u32 = 1172;
const OP_92_5: u32 = 1173;
const OP_92_6: u32 = 1174;
const OP_92_7: u32 = 1175;
const OP_93_0: u32 = 1176;
const OP_93_1: u32 = 1177;
const OP_93_2: u32 = 1178;
const OP_93_3: u32 = 1179;
const OP_93_4: u32 = 1180;
const OP_93_5: u32 = 1181;
const OP_93_6: u32 = 1182;
const OP_93_7: u32 = 1183;
const OP_94_0: u32 = 1184;
const OP_94_1: u32 = 1185;
const OP_94_2: u32 = 1186;
const OP_94_3: u32 = 1187;
const OP_94_4: u32 = 1188;
const OP_94_5: u32 = 1189;
const OP_94_6: u32 = 1190;
const OP_94_7: u32 = 1191;
const OP_95_0: u32 = 1192;
const OP_95_1: u32 = 1193;
const OP_95_2: u32 = 1194;
const OP_95_3: u32 = 1195;
const OP_95_4: u32 = 1196;
const OP_95_5: u32 = 1197;
const OP_95_6: u32 = 1198;
const OP_95_7: u32 = 1199;
const OP_96_0: u32 = 1200;
const OP_96_1: u32 = 1201;
const OP_96_2: u32 = 1202;
const OP_96_3: u32 = 1203;
const OP_96_4: u32 = 1204;
const OP_96_5: u32 = 1205;
const OP_96_6: u32 = 1206;
const OP_96_7: u32 = 1207;
const OP_97_0: u32 = 1208;
const OP_97_1: u32 = 1209;
const OP_97_2: u32 = 1210;
const OP_97_3: u32 = 1211;
const OP_97_4: u32 = 1212;
const OP_97_5: u32 = 1213;
const OP_97_6: u32 = 1214;
const OP_97_7: u32 = 1215;
const OP_98_0: u32 = 1216;
const OP_98_1: u32 = 1217;
const OP_98_2: u32 = 1218;
const OP_98_3: u32 = 1219;
const OP_98_4: u32 = 1220;
const OP_98_5: u32 = 1221;
const OP_98_6: u32 = 1222;
const OP_98_7: u32 = 1223;
const OP_99_0: u32 = 1224;
const OP_99_1: u32 = 1225;
const OP_99_2: u32 = 1226;
const OP_99_3: u32 = 1227;
const OP_99_4: u32 = 1228;
const OP_99_5: u32 = 1229;
const OP_99_6: u32 = 1230;
const OP_99_7: u32 = 1231;
const OP_9a_0: u32 = 1232;
const OP_9a_1: u32 = 1233;
const OP_9a_2: u32 = 1234;
const OP_9a_3: u32 = 1235;
const OP_9a_4: u32 = 1236;
const OP_9a_5: u32 = 1237;
const OP_9a_6: u32 = 1238;
const OP_9a_7: u32 = 1239;
const OP_9b_0: u32 = 1240;
const OP_9b_1: u32 = 1241;
const OP_9b_2: u32 = 1242;
const OP_9b_3: u32 = 1243;
const OP_9b_4: u32 = 1244;
const OP_9b_5: u32 = 1245;
const OP_9b_6: u32 = 1246;
const OP_9b_7: u32 = 1247;
const OP_9c_0: u32 = 1248;
const OP_9c_1: u32 = 1249;
const OP_9c_2: u32 = 1250;
const OP_9c_3: u32 = 1251;
const OP_9c_4: u32 = 1252;
const OP_9c_5: u32 = 1253;
const OP_9c_6: u32 = 1254;
const OP_9c_7: u32 = 1255;
const OP_9d_0: u32 = 1256;
const OP_9d_1: u32 = 1257;
const OP_9d_2: u32 = 1258;
const OP_9d_3: u32 = 1259;
const OP_9d_4: u32 = 1260;
const OP_9d_5: u32 = 1261;
const OP_9d_6: u32 = 1262;
const OP_9d_7: u32 = 1263;
const OP_9e_0: u32 = 1264;
const OP_9e_1: u32 = 1265;
const OP_9e_2: u32 = 1266;
const OP_9e_3: u32 = 1267;
const OP_9e_4: u32 = 1268;
const OP_9e_5: u32 = 1269;
const OP_9e_6: u32 = 1270;
const OP_9e_7: u32 = 1271;
const OP_9f_0: u32 = 1272;
const OP_9f_1: u32 = 1273;
const OP_9f_2: u32 = 1274;
const OP_9f_3: u32 = 1275;
const OP_9f_4: u32 = 1276;
const OP_9f_5: u32 = 1277;
const OP_9f_6: u32 = 1278;
const OP_9f_7: u32 = 1279;
const OP_a0_0: u32 = 1280;
const OP_a0_1: u32 = 1281;
const OP_a0_2: u32 = 1282;
const OP_a0_3: u32 = 1283;
const OP_a0_4: u32 = 1284;
const OP_a0_5: u32 = 1285;
const OP_a0_6: u32 = 1286;
const OP_a0_7: u32 = 1287;
const OP_a1_0: u32 = 1288;
const OP_a1_1: u32 = 1289;
const OP_a1_2: u32 = 1290;
const OP_a1_3: u32 = 1291;
const OP_a1_4: u32 = 1292;
const OP_a1_5: u32 = 1293;
const OP_a1_6: u32 = 1294;
const OP_a1_7: u32 = 1295;
const OP_a2_0: u32 = 1296;
const OP_a2_1: u32 = 1297;
const OP_a2_2: u32 = 1298;
const OP_a2_3: u32 = 1299;
const OP_a2_4: u32 = 1300;
const OP_a2_5: u32 = 1301;
const OP_a2_6: u32 = 1302;
const OP_a2_7: u32 = 1303;
const OP_a3_0: u32 = 1304;
const OP_a3_1: u32 = 1305;
const OP_a3_2: u32 = 1306;
const OP_a3_3: u32 = 1307;
const OP_a3_4: u32 = 1308;
const OP_a3_5: u32 = 1309;
const OP_a3_6: u32 = 1310;
const OP_a3_7: u32 = 1311;
const OP_a4_0: u32 = 1312;
const OP_a4_1: u32 = 1313;
const OP_a4_2: u32 = 1314;
const OP_a4_3: u32 = 1315;
const OP_a4_4: u32 = 1316;
const OP_a4_5: u32 = 1317;
const OP_a4_6: u32 = 1318;
const OP_a4_7: u32 = 1319;
const OP_a5_0: u32 = 1320;
const OP_a5_1: u32 = 1321;
const OP_a5_2: u32 = 1322;
const OP_a5_3: u32 = 1323;
const OP_a5_4: u32 = 1324;
const OP_a5_5: u32 = 1325;
const OP_a5_6: u32 = 1326;
const OP_a5_7: u32 = 1327;
const OP_a6_0: u32 = 1328;
const OP_a6_1: u32 = 1329;
const OP_a6_2: u32 = 1330;
const OP_a6_3: u32 = 1331;
const OP_a6_4: u32 = 1332;
const OP_a6_5: u32 = 1333;
const OP_a6_6: u32 = 1334;
const OP_a6_7: u32 = 1335;
const OP_a7_0: u32 = 1336;
const OP_a7_1: u32 = 1337;
const OP_a7_2: u32 = 1338;
const OP_a7_3: u32 = 1339;
const OP_a7_4: u32 = 1340;
const OP_a7_5: u32 = 1341;
const OP_a7_6: u32 = 1342;
const OP_a7_7: u32 = 1343;
const OP_a8_0: u32 = 1344;
const OP_a8_1: u32 = 1345;
const OP_a8_2: u32 = 1346;
const OP_a8_3: u32 = 1347;
const OP_a8_4: u32 = 1348;
const OP_a8_5: u32 = 1349;
const OP_a8_6: u32 = 1350;
const OP_a8_7: u32 = 1351;
const OP_a9_0: u32 = 1352;
const OP_a9_1: u32 = 1353;
const OP_a9_2: u32 = 1354;
const OP_a9_3: u32 = 1355;
const OP_a9_4: u32 = 1356;
const OP_a9_5: u32 = 1357;
const OP_a9_6: u32 = 1358;
const OP_a9_7: u32 = 1359;
const OP_aa_0: u32 = 1360;
const OP_aa_1: u32 = 1361;
const OP_aa_2: u32 = 1362;
const OP_aa_3: u32 = 1363;
const OP_aa_4: u32 = 1364;
const OP_aa_5: u32 = 1365;
const OP_aa_6: u32 = 1366;
const OP_aa_7: u32 = 1367;
const OP_ab_0: u32 = 1368;
const OP_ab_1: u32 = 1369;
const OP_ab_2: u32 = 1370;
const OP_ab_3: u32 = 1371;
const OP_ab_4: u32 = 1372;
const OP_ab_5: u32 = 1373;
const OP_ab_6: u32 = 1374;
const OP_ab_7: u32 = 1375;
const OP_ac_0: u32 = 1376;
const OP_ac_1: u32 = 1377;
const OP_ac_2: u32 = 1378;
const OP_ac_3: u32 = 1379;
const OP_ac_4: u32 = 1380;
const OP_ac_5: u32 = 1381;
const OP_ac_6: u32 = 1382;
const OP_ac_7: u32 = 1383;
const OP_ad_0: u32 = 1384;
const OP_ad_1: u32 = 1385;
const OP_ad_2: u32 = 1386;
const OP_ad_3: u32 = 1387;
const OP_ad_4: u32 = 1388;
const OP_ad_5: u32 = 1389;
const OP_ad_6: u32 = 1390;
const OP_ad_7: u32 = 1391;
const OP_ae_0: u32 = 1392;
const OP_ae_1: u32 = 1393;
const OP_ae_2: u32 = 1394;
const OP_ae_3: u32 = 1395;
const OP_ae_4: u32 = 1396;
const OP_ae_5: u32 = 1397;
const OP_ae_6: u32 = 1398;
const OP_ae_7: u32 = 1399;
const OP_af_0: u32 = 1400;
const OP_af_1: u32 = 1401;
const OP_af_2: u32 = 1402;
const OP_af_3: u32 = 1403;
const OP_af_4: u32 = 1404;
const OP_af_5: u32 = 1405;
const OP_af_6: u32 = 1406;
const OP_af_7: u32 = 1407;
const OP_b0_0: u32 = 1408;
const OP_b0_1: u32 = 1409;
const OP_b0_2: u32 = 1410;
const OP_b0_3: u32 = 1411;
const OP_b0_4: u32 = 1412;
const OP_b0_5: u32 = 1413;
const OP_b0_6: u32 = 1414;
const OP_b0_7: u32 = 1415;
const OP_b1_0: u32 = 1416;
const OP_b1_1: u32 = 1417;
const OP_b1_2: u32 = 1418;
const OP_b1_3: u32 = 1419;
const OP_b1_4: u32 = 1420;
const OP_b1_5: u32 = 1421;
const OP_b1_6: u32 = 1422;
const OP_b1_7: u32 = 1423;
const OP_b2_0: u32 = 1424;
const OP_b2_1: u32 = 1425;
const OP_b2_2: u32 = 1426;
const OP_b2_3: u32 = 1427;
const OP_b2_4: u32 = 1428;
const OP_b2_5: u32 = 1429;
const OP_b2_6: u32 = 1430;
const OP_b2_7: u32 = 1431;
const OP_b3_0: u32 = 1432;
const OP_b3_1: u32 = 1433;
const OP_b3_2: u32 = 1434;
const OP_b3_3: u32 = 1435;
const OP_b3_4: u32 = 1436;
const OP_b3_5: u32 = 1437;
const OP_b3_6: u32 = 1438;
const OP_b3_7: u32 = 1439;
const OP_b4_0: u32 = 1440;
const OP_b4_1: u32 = 1441;
const OP_b4_2: u32 = 1442;
const OP_b4_3: u32 = 1443;
const OP_b4_4: u32 = 1444;
const OP_b4_5: u32 = 1445;
const OP_b4_6: u32 = 1446;
const OP_b4_7: u32 = 1447;
const OP_b5_0: u32 = 1448;
const OP_b5_1: u32 = 1449;
const OP_b5_2: u32 = 1450;
const OP_b5_3: u32 = 1451;
const OP_b5_4: u32 = 1452;
const OP_b5_5: u32 = 1453;
const OP_b5_6: u32 = 1454;
const OP_b5_7: u32 = 1455;
const OP_b6_0: u32 = 1456;
const OP_b6_1: u32 = 1457;
const OP_b6_2: u32 = 1458;
const OP_b6_3: u32 = 1459;
const OP_b6_4: u32 = 1460;
const OP_b6_5: u32 = 1461;
const OP_b6_6: u32 = 1462;
const OP_b6_7: u32 = 1463;
const OP_b7_0: u32 = 1464;
const OP_b7_1: u32 = 1465;
const OP_b7_2: u32 = 1466;
const OP_b7_3: u32 = 1467;
const OP_b7_4: u32 = 1468;
const OP_b7_5: u32 = 1469;
const OP_b7_6: u32 = 1470;
const OP_b7_7: u32 = 1471;
const OP_b8_0: u32 = 1472;
const OP_b8_1: u32 = 1473;
const OP_b8_2: u32 = 1474;
const OP_b8_3: u32 = 1475;
const OP_b8_4: u32 = 1476;
const OP_b8_5: u32 = 1477;
const OP_b8_6: u32 = 1478;
const OP_b8_7: u32 = 1479;
const OP_b9_0: u32 = 1480;
const OP_b9_1: u32 = 1481;
const OP_b9_2: u32 = 1482;
const OP_b9_3: u32 = 1483;
const OP_b9_4: u32 = 1484;
const OP_b9_5: u32 = 1485;
const OP_b9_6: u32 = 1486;
const OP_b9_7: u32 = 1487;
const OP_ba_0: u32 = 1488;
const OP_ba_1: u32 = 1489;
const OP_ba_2: u32 = 1490;
const OP_ba_3: u32 = 1491;
const OP_ba_4: u32 = 1492;
const OP_ba_5: u32 = 1493;
const OP_ba_6: u32 = 1494;
const OP_ba_7: u32 = 1495;
const OP_bb_0: u32 = 1496;
const OP_bb_1: u32 = 1497;
const OP_bb_2: u32 = 1498;
const OP_bb_3: u32 = 1499;
const OP_bb_4: u32 = 1500;
const OP_bb_5: u32 = 1501;
const OP_bb_6: u32 = 1502;
const OP_bb_7: u32 = 1503;
const OP_bc_0: u32 = 1504;
const OP_bc_1: u32 = 1505;
const OP_bc_2: u32 = 1506;
const OP_bc_3: u32 = 1507;
const OP_bc_4: u32 = 1508;
const OP_bc_5: u32 = 1509;
const OP_bc_6: u32 = 1510;
const OP_bc_7: u32 = 1511;
const OP_bd_0: u32 = 1512;
const OP_bd_1: u32 = 1513;
const OP_bd_2: u32 = 1514;
const OP_bd_3: u32 = 1515;
const OP_bd_4: u32 = 1516;
const OP_bd_5: u32 = 1517;
const OP_bd_6: u32 = 1518;
const OP_bd_7: u32 = 1519;
const OP_be_0: u32 = 1520;
const OP_be_1: u32 = 1521;
const OP_be_2: u32 = 1522;
const OP_be_3: u32 = 1523;
const OP_be_4: u32 = 1524;
const OP_be_5: u32 = 1525;
const OP_be_6: u32 = 1526;
const OP_be_7: u32 = 1527;
const OP_bf_0: u32 = 1528;
const OP_bf_1: u32 = 1529;
const OP_bf_2: u32 = 1530;
const OP_bf_3: u32 = 1531;
const OP_bf_4: u32 = 1532;
const OP_bf_5: u32 = 1533;
const OP_bf_6: u32 = 1534;
const OP_bf_7: u32 = 1535;
const OP_c0_0: u32 = 1536;
const OP_c0_1: u32 = 1537;
const OP_c0_2: u32 = 1538;
const OP_c0_3: u32 = 1539;
const OP_c0_4: u32 = 1540;
const OP_c0_5: u32 = 1541;
const OP_c0_6: u32 = 1542;
const OP_c0_7: u32 = 1543;
const OP_c1_0: u32 = 1544;
const OP_c1_1: u32 = 1545;
const OP_c1_2: u32 = 1546;
const OP_c1_3: u32 = 1547;
const OP_c1_4: u32 = 1548;
const OP_c1_5: u32 = 1549;
const OP_c1_6: u32 = 1550;
const OP_c1_7: u32 = 1551;
const OP_c2_0: u32 = 1552;
const OP_c2_1: u32 = 1553;
const OP_c2_2: u32 = 1554;
const OP_c2_3: u32 = 1555;
const OP_c2_4: u32 = 1556;
const OP_c2_5: u32 = 1557;
const OP_c2_6: u32 = 1558;
const OP_c2_7: u32 = 1559;
const OP_c3_0: u32 = 1560;
const OP_c3_1: u32 = 1561;
const OP_c3_2: u32 = 1562;
const OP_c3_3: u32 = 1563;
const OP_c3_4: u32 = 1564;
const OP_c3_5: u32 = 1565;
const OP_c3_6: u32 = 1566;
const OP_c3_7: u32 = 1567;
const OP_c4_0: u32 = 1568;
const OP_c4_1: u32 = 1569;
const OP_c4_2: u32 = 1570;
const OP_c4_3: u32 = 1571;
const OP_c4_4: u32 = 1572;
const OP_c4_5: u32 = 1573;
const OP_c4_6: u32 = 1574;
const OP_c4_7: u32 = 1575;
const OP_c5_0: u32 = 1576;
const OP_c5_1: u32 = 1577;
const OP_c5_2: u32 = 1578;
const OP_c5_3: u32 = 1579;
const OP_c5_4: u32 = 1580;
const OP_c5_5: u32 = 1581;
const OP_c5_6: u32 = 1582;
const OP_c5_7: u32 = 1583;
const OP_c6_0: u32 = 1584;
const OP_c6_1: u32 = 1585;
const OP_c6_2: u32 = 1586;
const OP_c6_3: u32 = 1587;
const OP_c6_4: u32 = 1588;
const OP_c6_5: u32 = 1589;
const OP_c6_6: u32 = 1590;
const OP_c6_7: u32 = 1591;
const OP_c7_0: u32 = 1592;
const OP_c7_1: u32 = 1593;
const OP_c7_2: u32 = 1594;
const OP_c7_3: u32 = 1595;
const OP_c7_4: u32 = 1596;
const OP_c7_5: u32 = 1597;
const OP_c7_6: u32 = 1598;
const OP_c7_7: u32 = 1599;
const OP_c8_0: u32 = 1600;
const OP_c8_1: u32 = 1601;
const OP_c8_2: u32 = 1602;
const OP_c8_3: u32 = 1603;
const OP_c8_4: u32 = 1604;
const OP_c8_5: u32 = 1605;
const OP_c8_6: u32 = 1606;
const OP_c8_7: u32 = 1607;
const OP_c9_0: u32 = 1608;
const OP_c9_1: u32 = 1609;
const OP_c9_2: u32 = 1610;
const OP_c9_3: u32 = 1611;
const OP_c9_4: u32 = 1612;
const OP_c9_5: u32 = 1613;
const OP_c9_6: u32 = 1614;
const OP_c9_7: u32 = 1615;
const OP_ca_0: u32 = 1616;
const OP_ca_1: u32 = 1617;
const OP_ca_2: u32 = 1618;
const OP_ca_3: u32 = 1619;
const OP_ca_4: u32 = 1620;
const OP_ca_5: u32 = 1621;
const OP_ca_6: u32 = 1622;
const OP_ca_7: u32 = 1623;
const OP_cb_0: u32 = 1624;
const OP_cb_1: u32 = 1625;
const OP_cb_2: u32 = 1626;
const OP_cb_3: u32 = 1627;
const OP_cb_4: u32 = 1628;
const OP_cb_5: u32 = 1629;
const OP_cb_6: u32 = 1630;
const OP_cb_7: u32 = 1631;
const OP_cc_0: u32 = 1632;
const OP_cc_1: u32 = 1633;
const OP_cc_2: u32 = 1634;
const OP_cc_3: u32 = 1635;
const OP_cc_4: u32 = 1636;
const OP_cc_5: u32 = 1637;
const OP_cc_6: u32 = 1638;
const OP_cc_7: u32 = 1639;
const OP_cd_0: u32 = 1640;
const OP_cd_1: u32 = 1641;
const OP_cd_2: u32 = 1642;
const OP_cd_3: u32 = 1643;
const OP_cd_4: u32 = 1644;
const OP_cd_5: u32 = 1645;
const OP_cd_6: u32 = 1646;
const OP_cd_7: u32 = 1647;
const OP_ce_0: u32 = 1648;
const OP_ce_1: u32 = 1649;
const OP_ce_2: u32 = 1650;
const OP_ce_3: u32 = 1651;
const OP_ce_4: u32 = 1652;
const OP_ce_5: u32 = 1653;
const OP_ce_6: u32 = 1654;
const OP_ce_7: u32 = 1655;
const OP_cf_0: u32 = 1656;
const OP_cf_1: u32 = 1657;
const OP_cf_2: u32 = 1658;
const OP_cf_3: u32 = 1659;
const OP_cf_4: u32 = 1660;
const OP_cf_5: u32 = 1661;
const OP_cf_6: u32 = 1662;
const OP_cf_7: u32 = 1663;
const OP_d0_0: u32 = 1664;
const OP_d0_1: u32 = 1665;
const OP_d0_2: u32 = 1666;
const OP_d0_3: u32 = 1667;
const OP_d0_4: u32 = 1668;
const OP_d0_5: u32 = 1669;
const OP_d0_6: u32 = 1670;
const OP_d0_7: u32 = 1671;
const OP_d1_0: u32 = 1672;
const OP_d1_1: u32 = 1673;
const OP_d1_2: u32 = 1674;
const OP_d1_3: u32 = 1675;
const OP_d1_4: u32 = 1676;
const OP_d1_5: u32 = 1677;
const OP_d1_6: u32 = 1678;
const OP_d1_7: u32 = 1679;
const OP_d2_0: u32 = 1680;
const OP_d2_1: u32 = 1681;
const OP_d2_2: u32 = 1682;
const OP_d2_3: u32 = 1683;
const OP_d2_4: u32 = 1684;
const OP_d2_5: u32 = 1685;
const OP_d2_6: u32 = 1686;
const OP_d2_7: u32 = 1687;
const OP_d3_0: u32 = 1688;
const OP_d3_1: u32 = 1689;
const OP_d3_2: u32 = 1690;
const OP_d3_3: u32 = 1691;
const OP_d3_4: u32 = 1692;
const OP_d3_5: u32 = 1693;
const OP_d3_6: u32 = 1694;
const OP_d3_7: u32 = 1695;
const OP_d4_0: u32 = 1696;
const OP_d4_1: u32 = 1697;
const OP_d4_2: u32 = 1698;
const OP_d4_3: u32 = 1699;
const OP_d4_4: u32 = 1700;
const OP_d4_5: u32 = 1701;
const OP_d4_6: u32 = 1702;
const OP_d4_7: u32 = 1703;
const OP_d5_0: u32 = 1704;
const OP_d5_1: u32 = 1705;
const OP_d5_2: u32 = 1706;
const OP_d5_3: u32 = 1707;
const OP_d5_4: u32 = 1708;
const OP_d5_5: u32 = 1709;
const OP_d5_6: u32 = 1710;
const OP_d5_7: u32 = 1711;
const OP_d6_0: u32 = 1712;
const OP_d6_1: u32 = 1713;
const OP_d6_2: u32 = 1714;
const OP_d6_3: u32 = 1715;
const OP_d6_4: u32 = 1716;
const OP_d6_5: u32 = 1717;
const OP_d6_6: u32 = 1718;
const OP_d6_7: u32 = 1719;
const OP_d7_0: u32 = 1720;
const OP_d7_1: u32 = 1721;
const OP_d7_2: u32 = 1722;
const OP_d7_3: u32 = 1723;
const OP_d7_4: u32 = 1724;
const OP_d7_5: u32 = 1725;
const OP_d7_6: u32 = 1726;
const OP_d7_7: u32 = 1727;
const OP_d8_0: u32 = 1728;
const OP_d8_1: u32 = 1729;
const OP_d8_2: u32 = 1730;
const OP_d8_3: u32 = 1731;
const OP_d8_4: u32 = 1732;
const OP_d8_5: u32 = 1733;
const OP_d8_6: u32 = 1734;
const OP_d8_7: u32 = 1735;
const OP_d9_0: u32 = 1736;
const OP_d9_1: u32 = 1737;
const OP_d9_2: u32 = 1738;
const OP_d9_3: u32 = 1739;
const OP_d9_4: u32 = 1740;
const OP_d9_5: u32 = 1741;
const OP_d9_6: u32 = 1742;
const OP_d9_7: u32 = 1743;
const OP_da_0: u32 = 1744;
const OP_da_1: u32 = 1745;
const OP_da_2: u32 = 1746;
const OP_da_3: u32 = 1747;
const OP_da_4: u32 = 1748;
const OP_da_5: u32 = 1749;
const OP_da_6: u32 = 1750;
const OP_da_7: u32 = 1751;
const OP_db_0: u32 = 1752;
const OP_db_1: u32 = 1753;
const OP_db_2: u32 = 1754;
const OP_db_3: u32 = 1755;
const OP_db_4: u32 = 1756;
const OP_db_5: u32 = 1757;
const OP_db_6: u32 = 1758;
const OP_db_7: u32 = 1759;
const OP_dc_0: u32 = 1760;
const OP_dc_1: u32 = 1761;
const OP_dc_2: u32 = 1762;
const OP_dc_3: u32 = 1763;
const OP_dc_4: u32 = 1764;
const OP_dc_5: u32 = 1765;
const OP_dc_6: u32 = 1766;
const OP_dc_7: u32 = 1767;
const OP_dd_0: u32 = 1768;
const OP_dd_1: u32 = 1769;
const OP_dd_2: u32 = 1770;
const OP_dd_3: u32 = 1771;
const OP_dd_4: u32 = 1772;
const OP_dd_5: u32 = 1773;
const OP_dd_6: u32 = 1774;
const OP_dd_7: u32 = 1775;
const OP_de_0: u32 = 1776;
const OP_de_1: u32 = 1777;
const OP_de_2: u32 = 1778;
const OP_de_3: u32 = 1779;
const OP_de_4: u32 = 1780;
const OP_de_5: u32 = 1781;
const OP_de_6: u32 = 1782;
const OP_de_7: u32 = 1783;
const OP_df_0: u32 = 1784;
const OP_df_1: u32 = 1785;
const OP_df_2: u32 = 1786;
const OP_df_3: u32 = 1787;
const OP_df_4: u32 = 1788;
const OP_df_5: u32 = 1789;
const OP_df_6: u32 = 1790;
const OP_df_7: u32 = 1791;
const OP_e0_0: u32 = 1792;
const OP_e0_1: u32 = 1793;
const OP_e0_2: u32 = 1794;
const OP_e0_3: u32 = 1795;
const OP_e0_4: u32 = 1796;
const OP_e0_5: u32 = 1797;
const OP_e0_6: u32 = 1798;
const OP_e0_7: u32 = 1799;
const OP_e1_0: u32 = 1800;
const OP_e1_1: u32 = 1801;
const OP_e1_2: u32 = 1802;
const OP_e1_3: u32 = 1803;
const OP_e1_4: u32 = 1804;
const OP_e1_5: u32 = 1805;
const OP_e1_6: u32 = 1806;
const OP_e1_7: u32 = 1807;
const OP_e2_0: u32 = 1808;
const OP_e2_1: u32 = 1809;
const OP_e2_2: u32 = 1810;
const OP_e2_3: u32 = 1811;
const OP_e2_4: u32 = 1812;
const OP_e2_5: u32 = 1813;
const OP_e2_6: u32 = 1814;
const OP_e2_7: u32 = 1815;
const OP_e3_0: u32 = 1816;
const OP_e3_1: u32 = 1817;
const OP_e3_2: u32 = 1818;
const OP_e3_3: u32 = 1819;
const OP_e3_4: u32 = 1820;
const OP_e3_5: u32 = 1821;
const OP_e3_6: u32 = 1822;
const OP_e3_7: u32 = 1823;
const OP_e4_0: u32 = 1824;
const OP_e4_1: u32 = 1825;
const OP_e4_2: u32 = 1826;
const OP_e4_3: u32 = 1827;
const OP_e4_4: u32 = 1828;
const OP_e4_5: u32 = 1829;
const OP_e4_6: u32 = 1830;
const OP_e4_7: u32 = 1831;
const OP_e5_0: u32 = 1832;
const OP_e5_1: u32 = 1833;
const OP_e5_2: u32 = 1834;
const OP_e5_3: u32 = 1835;
const OP_e5_4: u32 = 1836;
const OP_e5_5: u32 = 1837;
const OP_e5_6: u32 = 1838;
const OP_e5_7: u32 = 1839;
const OP_e6_0: u32 = 1840;
const OP_e6_1: u32 = 1841;
const OP_e6_2: u32 = 1842;
const OP_e6_3: u32 = 1843;
const OP_e6_4: u32 = 1844;
const OP_e6_5: u32 = 1845;
const OP_e6_6: u32 = 1846;
const OP_e6_7: u32 = 1847;
const OP_e7_0: u32 = 1848;
const OP_e7_1: u32 = 1849;
const OP_e7_2: u32 = 1850;
const OP_e7_3: u32 = 1851;
const OP_e7_4: u32 = 1852;
const OP_e7_5: u32 = 1853;
const OP_e7_6: u32 = 1854;
const OP_e7_7: u32 = 1855;
const OP_e8_0: u32 = 1856;
const OP_e8_1: u32 = 1857;
const OP_e8_2: u32 = 1858;
const OP_e8_3: u32 = 1859;
const OP_e8_4: u32 = 1860;
const OP_e8_5: u32 = 1861;
const OP_e8_6: u32 = 1862;
const OP_e8_7: u32 = 1863;
const OP_e9_0: u32 = 1864;
const OP_e9_1: u32 = 1865;
const OP_e9_2: u32 = 1866;
const OP_e9_3: u32 = 1867;
const OP_e9_4: u32 = 1868;
const OP_e9_5: u32 = 1869;
const OP_e9_6: u32 = 1870;
const OP_e9_7: u32 = 1871;
const OP_ea_0: u32 = 1872;
const OP_ea_1: u32 = 1873;
const OP_ea_2: u32 = 1874;
const OP_ea_3: u32 = 1875;
const OP_ea_4: u32 = 1876;
const OP_ea_5: u32 = 1877;
const OP_ea_6: u32 = 1878;
const OP_ea_7: u32 = 1879;
const OP_eb_0: u32 = 1880;
const OP_eb_1: u32 = 1881;
const OP_eb_2: u32 = 1882;
const OP_eb_3: u32 = 1883;
const OP_eb_4: u32 = 1884;
const OP_eb_5: u32 = 1885;
const OP_eb_6: u32 = 1886;
const OP_eb_7: u32 = 1887;
const OP_ec_0: u32 = 1888;
const OP_ec_1: u32 = 1889;
const OP_ec_2: u32 = 1890;
const OP_ec_3: u32 = 1891;
const OP_ec_4: u32 = 1892;
const OP_ec_5: u32 = 1893;
const OP_ec_6: u32 = 1894;
const OP_ec_7: u32 = 1895;
const OP_ed_0: u32 = 1896;
const OP_ed_1: u32 = 1897;
const OP_ed_2: u32 = 1898;
const OP_ed_3: u32 = 1899;
const OP_ed_4: u32 = 1900;
const OP_ed_5: u32 = 1901;
const OP_ed_6: u32 = 1902;
const OP_ed_7: u32 = 1903;
const OP_ee_0: u32 = 1904;
const OP_ee_1: u32 = 1905;
const OP_ee_2: u32 = 1906;
const OP_ee_3: u32 = 1907;
const OP_ee_4: u32 = 1908;
const OP_ee_5: u32 = 1909;
const OP_ee_6: u32 = 1910;
const OP_ee_7: u32 = 1911;
const OP_ef_0: u32 = 1912;
const OP_ef_1: u32 = 1913;
const OP_ef_2: u32 = 1914;
const OP_ef_3: u32 = 1915;
const OP_ef_4: u32 = 1916;
const OP_ef_5: u32 = 1917;
const OP_ef_6: u32 = 1918;
const OP_ef_7: u32 = 1919;
const OP_f0_0: u32 = 1920;
const OP_f0_1: u32 = 1921;
const OP_f0_2: u32 = 1922;
const OP_f0_3: u32 = 1923;
const OP_f0_4: u32 = 1924;
const OP_f0_5: u32 = 1925;
const OP_f0_6: u32 = 1926;
const OP_f0_7: u32 = 1927;
const OP_f1_0: u32 = 1928;
const OP_f1_1: u32 = 1929;
const OP_f1_2: u32 = 1930;
const OP_f1_3: u32 = 1931;
const OP_f1_4: u32 = 1932;
const OP_f1_5: u32 = 1933;
const OP_f1_6: u32 = 1934;
const OP_f1_7: u32 = 1935;
const OP_f2_0: u32 = 1936;
const OP_f2_1: u32 = 1937;
const OP_f2_2: u32 = 1938;
const OP_f2_3: u32 = 1939;
const OP_f2_4: u32 = 1940;
const OP_f2_5: u32 = 1941;
const OP_f2_6: u32 = 1942;
const OP_f2_7: u32 = 1943;
const OP_f3_0: u32 = 1944;
const OP_f3_1: u32 = 1945;
const OP_f3_2: u32 = 1946;
const OP_f3_3: u32 = 1947;
const OP_f3_4: u32 = 1948;
const OP_f3_5: u32 = 1949;
const OP_f3_6: u32 = 1950;
const OP_f3_7: u32 = 1951;
const OP_f4_0: u32 = 1952;
const OP_f4_1: u32 = 1953;
const OP_f4_2: u32 = 1954;
const OP_f4_3: u32 = 1955;
const OP_f4_4: u32 = 1956;
const OP_f4_5: u32 = 1957;
const OP_f4_6: u32 = 1958;
const OP_f4_7: u32 = 1959;
const OP_f5_0: u32 = 1960;
const OP_f5_1: u32 = 1961;
const OP_f5_2: u32 = 1962;
const OP_f5_3: u32 = 1963;
const OP_f5_4: u32 = 1964;
const OP_f5_5: u32 = 1965;
const OP_f5_6: u32 = 1966;
const OP_f5_7: u32 = 1967;
const OP_f6_0: u32 = 1968;
const OP_f6_1: u32 = 1969;
const OP_f6_2: u32 = 1970;
const OP_f6_3: u32 = 1971;
const OP_f6_4: u32 = 1972;
const OP_f6_5: u32 = 1973;
const OP_f6_6: u32 = 1974;
const OP_f6_7: u32 = 1975;
const OP_f7_0: u32 = 1976;
const OP_f7_1: u32 = 1977;
const OP_f7_2: u32 = 1978;
const OP_f7_3: u32 = 1979;
const OP_f7_4: u32 = 1980;
const OP_f7_5: u32 = 1981;
const OP_f7_6: u32 = 1982;
const OP_f7_7: u32 = 1983;
const OP_f8_0: u32 = 1984;
const OP_f8_1: u32 = 1985;
const OP_f8_2: u32 = 1986;
const OP_f8_3: u32 = 1987;
const OP_f8_4: u32 = 1988;
const OP_f8_5: u32 = 1989;
const OP_f8_6: u32 = 1990;
const OP_f8_7: u32 = 1991;
const OP_f9_0: u32 = 1992;
const OP_f9_1: u32 = 1993;
const OP_f9_2: u32 = 1994;
const OP_f9_3: u32 = 1995;
const OP_f9_4: u32 = 1996;
const OP_f9_5: u32 = 1997;
const OP_f9_6: u32 = 1998;
const OP_f9_7: u32 = 1999;
const OP_fa_0: u32 = 2000;
const OP_fa_1: u32 = 2001;
const OP_fa_2: u32 = 2002;
const OP_fa_3: u32 = 2003;
const OP_fa_4: u32 = 2004;
const OP_fa_5: u32 = 2005;
const OP_fa_6: u32 = 2006;
const OP_fa_7: u32 = 2007;
const OP_fb_0: u32 = 2008;
const OP_fb_1: u32 = 2009;
const OP_fb_2: u32 = 2010;
const OP_fb_3: u32 = 2011;
const OP_fb_4: u32 = 2012;
const OP_fb_5: u32 = 2013;
const OP_fb_6: u32 = 2014;
const OP_fb_7: u32 = 2015;
const OP_fc_0: u32 = 2016;
const OP_fc_1: u32 = 2017;
const OP_fc_2: u32 = 2018;
const OP_fc_3: u32 = 2019;
const OP_fc_4: u32 = 2020;
const OP_fc_5: u32 = 2021;
const OP_fc_6: u32 = 2022;
const OP_fc_7: u32 = 2023;
const OP_fd_0: u32 = 2024;
const OP_fd_1: u32 = 2025;
const OP_fd_2: u32 = 2026;
const OP_fd_3: u32 = 2027;
const OP_fd_4: u32 = 2028;
const OP_fd_5: u32 = 2029;
const OP_fd_6: u32 = 2030;
const OP_fd_7: u32 = 2031;
const OP_fe_0: u32 = 2032;
const OP_fe_1: u32 = 2033;
const OP_fe_2: u32 = 2034;
const OP_fe_3: u32 = 2035;
const OP_fe_4: u32 = 2036;
const OP_fe_5: u32 = 2037;
const OP_fe_6: u32 = 2038;
const OP_fe_7: u32 = 2039;
const OP_ff_0: u32 = 2040;
const OP_ff_1: u32 = 2041;
const OP_ff_2: u32 = 2042;
const OP_ff_3: u32 = 2043;
const OP_ff_4: u32 = 2044;
const OP_ff_5: u32 = 2045;
const OP_ff_6: u32 = 2046;
const OP_ff_7: u32 = 2047;

pub fn new_exec(op_cyc: u32, cpu: &mut CPU, bus: &mut Bus, ctrl: &mut Control) {
    match op_cyc {
        OP_00_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_00_1 => {
            cpu.pc = cpu.pc.wrapping_add(1);
            let res = ctrl.res || (cpu.intg & !(cpu.nmi_pending || cpu.irq_pending));
            if res {
                cpu.read_sp(bus); // dummy read
            } else {
                cpu.write_sp(bus, (cpu.pc >> 8) & 0xff);
            }
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        }
        OP_00_2 => {
            let res = ctrl.res || (cpu.intg & !(cpu.nmi_pending || cpu.irq_pending));
            if res {
                cpu.read_sp(bus); // dummy read
            } else {
                cpu.write_sp(bus, cpu.pc & 0xff);
            }
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        }
        OP_00_3 => {
            let res = ctrl.res || (cpu.intg & !(cpu.nmi_pending || cpu.irq_pending));
            // ??? is this here or at end of prev cycle?
            if res {
                cpu.vector = 0xfffc;
            } else if cpu.nmi_pending || ctrl.nmi {
                cpu.vector = 0xfffa;
            } else {
                cpu.vector = 0xfffe;
            }

            if res {
                cpu.read_sp(bus); // dummy read
            } else if cpu.intg {
                cpu.write_sp(bus, cpu.flags.0 & 0b1110_1111);
            } else {
                cpu.write_sp(bus, cpu.flags.0 | 0b0011_0000);
            }
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
        }
        OP_00_4 => {
            bus.read(cpu.vector); // low byte of target

            // ??? is this here or at start of next cycle?
            cpu.flags.update_i(true);
            ctrl.res = false;
            cpu.intg = false;
        }
        OP_00_5 => {
            let vec_lo = bus.data;
            bus.read(cpu.vector.wrapping_add(1)); // high byte of target
            cpu.vector = vec_lo;
        }
        OP_00_6 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_00_7 => assert!(false),
        OP_01_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_01_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_01_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_01_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_01_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_01_5 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_01_6 => assert!(false),
        OP_01_7 => assert!(false),
        OP_02_0 => {
            bus.read(cpu.pc);
        }
        OP_02_1 => {
            bus.read(0xffff);
        }
        OP_02_2 => {
            bus.read(0xfffe);
        }
        OP_02_3 => {
            bus.read(0xfffe);
        }
        OP_02_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_02_5 => {
            cpu.op_cycle -= 1;
        }
        OP_02_6 => assert!(false),
        OP_02_7 => assert!(false),
        OP_03_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_03_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_03_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_03_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_03_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_03_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_03_6 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_03_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_04_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_04_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_04_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_04_3 => assert!(false),
        OP_04_4 => assert!(false),
        OP_04_5 => assert!(false),
        OP_04_6 => assert!(false),
        OP_04_7 => assert!(false),
        OP_05_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_05_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_05_2 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_05_3 => assert!(false),
        OP_05_4 => assert!(false),
        OP_05_5 => assert!(false),
        OP_05_6 => assert!(false),
        OP_05_7 => assert!(false),
        OP_06_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_06_1 => {
            bus.read(bus.data); // operand
        }
        OP_06_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_06_3 => {
            let data = CPU::asl(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_06_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_06_5 => assert!(false),
        OP_06_6 => assert!(false),
        OP_06_7 => assert!(false),
        OP_07_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_07_1 => {
            bus.read(bus.data); // operand
        }
        OP_07_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_07_3 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_07_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_07_5 => assert!(false),
        OP_07_6 => assert!(false),
        OP_07_7 => assert!(false),
        OP_08_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_08_1 => {
            cpu.write_sp(bus, cpu.flags.0 | 0b0011_0000);
            cpu.poll_intg(ctrl);
        }
        OP_08_2 => {
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
            cpu.fetch(bus, ctrl);
        }
        OP_08_3 => assert!(false),
        OP_08_4 => assert!(false),
        OP_08_5 => assert!(false),
        OP_08_6 => assert!(false),
        OP_08_7 => assert!(false),
        OP_09_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_09_1 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_09_2 => assert!(false),
        OP_09_3 => assert!(false),
        OP_09_4 => assert!(false),
        OP_09_5 => assert!(false),
        OP_09_6 => assert!(false),
        OP_09_7 => assert!(false),
        OP_0a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_0a_1 => {
            cpu.a = CPU::asl(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_0a_2 => assert!(false),
        OP_0a_3 => assert!(false),
        OP_0a_4 => assert!(false),
        OP_0a_5 => assert!(false),
        OP_0a_6 => assert!(false),
        OP_0a_7 => assert!(false),
        OP_0b_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_0b_1 => {
            CPU::anc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_0b_2 => assert!(false),
        OP_0b_3 => assert!(false),
        OP_0b_4 => assert!(false),
        OP_0b_5 => assert!(false),
        OP_0b_6 => assert!(false),
        OP_0b_7 => assert!(false),
        OP_0c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0c_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_0c_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_0c_4 => assert!(false),
        OP_0c_5 => assert!(false),
        OP_0c_6 => assert!(false),
        OP_0c_7 => assert!(false),
        OP_0d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0d_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_0d_3 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_0d_4 => assert!(false),
        OP_0d_5 => assert!(false),
        OP_0d_6 => assert!(false),
        OP_0d_7 => assert!(false),
        OP_0e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0e_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_0e_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_0e_4 => {
            let data = CPU::asl(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_0e_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_0e_6 => assert!(false),
        OP_0e_7 => assert!(false),
        OP_0f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_0f_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_0f_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_0f_4 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_0f_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_0f_6 => assert!(false),
        OP_0f_7 => assert!(false),
        OP_10_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_10_1 => {
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if cpu.flags.n() {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_10_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_10_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_10_4 => assert!(false),
        OP_10_5 => assert!(false),
        OP_10_6 => assert!(false),
        OP_10_7 => assert!(false),
        OP_11_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_11_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_11_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_11_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_11_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_11_5 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_11_6 => assert!(false),
        OP_11_7 => assert!(false),
        OP_12_0 => {
            bus.read(cpu.pc);
        }
        OP_12_1 => {
            bus.read(0xffff);
        }
        OP_12_2 => {
            bus.read(0xfffe);
        }
        OP_12_3 => {
            bus.read(0xfffe);
        }
        OP_12_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_12_5 => {
            cpu.op_cycle -= 1;
        }
        OP_12_6 => assert!(false),
        OP_12_7 => assert!(false),
        OP_13_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_13_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_13_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_13_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_13_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_13_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_13_6 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_13_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_14_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_14_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_14_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_14_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_14_4 => assert!(false),
        OP_14_5 => assert!(false),
        OP_14_6 => assert!(false),
        OP_14_7 => assert!(false),
        OP_15_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_15_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_15_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_15_3 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_15_4 => assert!(false),
        OP_15_5 => assert!(false),
        OP_15_6 => assert!(false),
        OP_15_7 => assert!(false),
        OP_16_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_16_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_16_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_16_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_16_4 => {
            let data = CPU::asl(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_16_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_16_6 => assert!(false),
        OP_16_7 => assert!(false),
        OP_17_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_17_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_17_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_17_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_17_4 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_17_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_17_6 => assert!(false),
        OP_17_7 => assert!(false),
        OP_18_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_18_1 => {
            cpu.flags.update_c(false);
            cpu.fetch(bus, ctrl);
        }
        OP_18_2 => assert!(false),
        OP_18_3 => assert!(false),
        OP_18_4 => assert!(false),
        OP_18_5 => assert!(false),
        OP_18_6 => assert!(false),
        OP_18_7 => assert!(false),
        OP_19_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_19_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_19_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_19_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_19_4 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_19_5 => assert!(false),
        OP_19_6 => assert!(false),
        OP_19_7 => assert!(false),
        OP_1a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_1a_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_1a_2 => assert!(false),
        OP_1a_3 => assert!(false),
        OP_1a_4 => assert!(false),
        OP_1a_5 => assert!(false),
        OP_1a_6 => assert!(false),
        OP_1a_7 => assert!(false),
        OP_1b_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1b_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1b_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_1b_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_1b_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_1b_5 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_1b_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_1b_7 => assert!(false),
        OP_1c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1c_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.x);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
            }
        }
        OP_1c_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_1c_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_1c_5 => assert!(false),
        OP_1c_6 => assert!(false),
        OP_1c_7 => assert!(false),
        OP_1d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1d_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.x);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
            }
        }
        OP_1d_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_1d_4 => {
            CPU::ora(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_1d_5 => assert!(false),
        OP_1d_6 => assert!(false),
        OP_1d_7 => assert!(false),
        OP_1e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1e_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
        }
        OP_1e_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
        }
        OP_1e_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_1e_5 => {
            let data = CPU::asl(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_1e_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_1e_7 => assert!(false),
        OP_1f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_1f_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
        }
        OP_1f_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
        }
        OP_1f_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_1f_5 => {
            let data = CPU::slo(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_1f_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_1f_7 => assert!(false),
        OP_20_0 => {
            bus.read(cpu.pc); // low byte of target
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_20_1 => {
            cpu.vector = bus.data;
            cpu.read_sp(bus); // dummy read
        }
        OP_20_2 => {
            cpu.write_sp(bus, (cpu.pc >> 8) & 0xff);
        }
        OP_20_3 => {
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
            cpu.write_sp(bus, cpu.pc & 0xff);
        }
        OP_20_4 => {
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
            bus.read(cpu.pc); // high byte of target
            cpu.poll_intg(ctrl);
        }
        OP_20_5 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_20_6 => assert!(false),
        OP_20_7 => assert!(false),
        OP_21_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_21_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_21_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_21_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_21_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_21_5 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_21_6 => assert!(false),
        OP_21_7 => assert!(false),
        OP_22_0 => {
            bus.read(cpu.pc);
        }
        OP_22_1 => {
            bus.read(0xffff);
        }
        OP_22_2 => {
            bus.read(0xfffe);
        }
        OP_22_3 => {
            bus.read(0xfffe);
        }
        OP_22_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_22_5 => {
            cpu.op_cycle -= 1;
        }
        OP_22_6 => assert!(false),
        OP_22_7 => assert!(false),
        OP_23_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_23_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_23_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_23_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_23_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_23_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_23_6 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_23_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_24_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_24_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_24_2 => {
            CPU::bit(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_24_3 => assert!(false),
        OP_24_4 => assert!(false),
        OP_24_5 => assert!(false),
        OP_24_6 => assert!(false),
        OP_24_7 => assert!(false),
        OP_25_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_25_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_25_2 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_25_3 => assert!(false),
        OP_25_4 => assert!(false),
        OP_25_5 => assert!(false),
        OP_25_6 => assert!(false),
        OP_25_7 => assert!(false),
        OP_26_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_26_1 => {
            bus.read(bus.data); // operand
        }
        OP_26_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_26_3 => {
            let data = CPU::rol(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_26_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_26_5 => assert!(false),
        OP_26_6 => assert!(false),
        OP_26_7 => assert!(false),
        OP_27_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_27_1 => {
            bus.read(bus.data); // operand
        }
        OP_27_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_27_3 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_27_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_27_5 => assert!(false),
        OP_27_6 => assert!(false),
        OP_27_7 => assert!(false),
        OP_28_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_28_1 => {
            cpu.read_sp(bus); // dummy read
        }
        OP_28_2 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.read_sp(bus); // data
            cpu.poll_intg(ctrl);
        }
        OP_28_3 => {
            cpu.flags.set_from(bus.data, 0b11111111);
            cpu.fetch(bus, ctrl);
        }
        OP_28_4 => assert!(false),
        OP_28_5 => assert!(false),
        OP_28_6 => assert!(false),
        OP_28_7 => assert!(false),
        OP_29_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_29_1 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_29_2 => assert!(false),
        OP_29_3 => assert!(false),
        OP_29_4 => assert!(false),
        OP_29_5 => assert!(false),
        OP_29_6 => assert!(false),
        OP_29_7 => assert!(false),
        OP_2a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_2a_1 => {
            cpu.a = CPU::rol(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_2a_2 => assert!(false),
        OP_2a_3 => assert!(false),
        OP_2a_4 => assert!(false),
        OP_2a_5 => assert!(false),
        OP_2a_6 => assert!(false),
        OP_2a_7 => assert!(false),
        OP_2b_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_2b_1 => {
            CPU::anc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_2b_2 => assert!(false),
        OP_2b_3 => assert!(false),
        OP_2b_4 => assert!(false),
        OP_2b_5 => assert!(false),
        OP_2b_6 => assert!(false),
        OP_2b_7 => assert!(false),
        OP_2c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2c_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_2c_3 => {
            CPU::bit(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_2c_4 => assert!(false),
        OP_2c_5 => assert!(false),
        OP_2c_6 => assert!(false),
        OP_2c_7 => assert!(false),
        OP_2d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2d_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_2d_3 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_2d_4 => assert!(false),
        OP_2d_5 => assert!(false),
        OP_2d_6 => assert!(false),
        OP_2d_7 => assert!(false),
        OP_2e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2e_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_2e_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_2e_4 => {
            let data = CPU::rol(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_2e_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_2e_6 => assert!(false),
        OP_2e_7 => assert!(false),
        OP_2f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_2f_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_2f_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_2f_4 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_2f_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_2f_6 => assert!(false),
        OP_2f_7 => assert!(false),
        OP_30_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_30_1 => {
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !cpu.flags.n() {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_30_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_30_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_30_4 => assert!(false),
        OP_30_5 => assert!(false),
        OP_30_6 => assert!(false),
        OP_30_7 => assert!(false),
        OP_31_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_31_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_31_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_31_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_31_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_31_5 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_31_6 => assert!(false),
        OP_31_7 => assert!(false),
        OP_32_0 => {
            bus.read(cpu.pc);
        }
        OP_32_1 => {
            bus.read(0xffff);
        }
        OP_32_2 => {
            bus.read(0xfffe);
        }
        OP_32_3 => {
            bus.read(0xfffe);
        }
        OP_32_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_32_5 => {
            cpu.op_cycle -= 1;
        }
        OP_32_6 => assert!(false),
        OP_32_7 => assert!(false),
        OP_33_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_33_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_33_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_33_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_33_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_33_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_33_6 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_33_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_34_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_34_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_34_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_34_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_34_4 => assert!(false),
        OP_34_5 => assert!(false),
        OP_34_6 => assert!(false),
        OP_34_7 => assert!(false),
        OP_35_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_35_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_35_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_35_3 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_35_4 => assert!(false),
        OP_35_5 => assert!(false),
        OP_35_6 => assert!(false),
        OP_35_7 => assert!(false),
        OP_36_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_36_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_36_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_36_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_36_4 => {
            let data = CPU::rol(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_36_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_36_6 => assert!(false),
        OP_36_7 => assert!(false),
        OP_37_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_37_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_37_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_37_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_37_4 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_37_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_37_6 => assert!(false),
        OP_37_7 => assert!(false),
        OP_38_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_38_1 => {
            cpu.flags.update_c(true);
            cpu.fetch(bus, ctrl);
        }
        OP_38_2 => assert!(false),
        OP_38_3 => assert!(false),
        OP_38_4 => assert!(false),
        OP_38_5 => assert!(false),
        OP_38_6 => assert!(false),
        OP_38_7 => assert!(false),
        OP_39_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_39_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_39_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_39_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_39_4 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_39_5 => assert!(false),
        OP_39_6 => assert!(false),
        OP_39_7 => assert!(false),
        OP_3a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_3a_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_3a_2 => assert!(false),
        OP_3a_3 => assert!(false),
        OP_3a_4 => assert!(false),
        OP_3a_5 => assert!(false),
        OP_3a_6 => assert!(false),
        OP_3a_7 => assert!(false),
        OP_3b_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3b_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3b_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_3b_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_3b_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_3b_5 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_3b_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_3b_7 => assert!(false),
        OP_3c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3c_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.x);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
            }
        }
        OP_3c_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_3c_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_3c_5 => assert!(false),
        OP_3c_6 => assert!(false),
        OP_3c_7 => assert!(false),
        OP_3d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3d_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.x);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
            }
        }
        OP_3d_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_3d_4 => {
            CPU::and(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_3d_5 => assert!(false),
        OP_3d_6 => assert!(false),
        OP_3d_7 => assert!(false),
        OP_3e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3e_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
        }
        OP_3e_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
        }
        OP_3e_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_3e_5 => {
            let data = CPU::rol(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_3e_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_3e_7 => assert!(false),
        OP_3f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_3f_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.x)); // dummy read
        }
        OP_3f_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.x)); // operand
        }
        OP_3f_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_3f_5 => {
            let data = CPU::rla(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_3f_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_3f_7 => assert!(false),
        OP_40_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_40_1 => {
            cpu.read_sp(bus); // dummy read
        }
        OP_40_2 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.read_sp(bus);
        }
        OP_40_3 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.flags.set_from(bus.data, 0b11111111);
            cpu.read_sp(bus); // low byte of return address
        }
        OP_40_4 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.vector = bus.data;
            cpu.read_sp(bus); // high byte of return address
            cpu.poll_intg(ctrl);
        }
        OP_40_5 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_40_6 => assert!(false),
        OP_40_7 => assert!(false),
        OP_41_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_41_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_41_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_41_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_41_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_41_5 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_41_6 => assert!(false),
        OP_41_7 => assert!(false),
        OP_42_0 => {
            bus.read(cpu.pc);
        }
        OP_42_1 => {
            bus.read(0xffff);
        }
        OP_42_2 => {
            bus.read(0xfffe);
        }
        OP_42_3 => {
            bus.read(0xfffe);
        }
        OP_42_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_42_5 => {
            cpu.op_cycle -= 1;
        }
        OP_42_6 => assert!(false),
        OP_42_7 => assert!(false),
        OP_43_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_43_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_43_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_43_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_43_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_43_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_43_6 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_43_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_44_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_44_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_44_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_44_3 => assert!(false),
        OP_44_4 => assert!(false),
        OP_44_5 => assert!(false),
        OP_44_6 => assert!(false),
        OP_44_7 => assert!(false),
        OP_45_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_45_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_45_2 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_45_3 => assert!(false),
        OP_45_4 => assert!(false),
        OP_45_5 => assert!(false),
        OP_45_6 => assert!(false),
        OP_45_7 => assert!(false),
        OP_46_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_46_1 => {
            bus.read(bus.data); // operand
        }
        OP_46_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_46_3 => {
            let data = CPU::lsr(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_46_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_46_5 => assert!(false),
        OP_46_6 => assert!(false),
        OP_46_7 => assert!(false),
        OP_47_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_47_1 => {
            bus.read(bus.data); // operand
        }
        OP_47_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_47_3 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_47_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_47_5 => assert!(false),
        OP_47_6 => assert!(false),
        OP_47_7 => assert!(false),
        OP_48_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_48_1 => {
            cpu.write_sp(bus, cpu.a);
            cpu.poll_intg(ctrl);
        }
        OP_48_2 => {
            cpu.sp = cpu.sp.wrapping_sub(1) & 0xff;
            cpu.fetch(bus, ctrl);
        }
        OP_48_3 => assert!(false),
        OP_48_4 => assert!(false),
        OP_48_5 => assert!(false),
        OP_48_6 => assert!(false),
        OP_48_7 => assert!(false),
        OP_49_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_49_1 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_49_2 => assert!(false),
        OP_49_3 => assert!(false),
        OP_49_4 => assert!(false),
        OP_49_5 => assert!(false),
        OP_49_6 => assert!(false),
        OP_49_7 => assert!(false),
        OP_4a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_4a_1 => {
            cpu.a = CPU::lsr(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_4a_2 => assert!(false),
        OP_4a_3 => assert!(false),
        OP_4a_4 => assert!(false),
        OP_4a_5 => assert!(false),
        OP_4a_6 => assert!(false),
        OP_4a_7 => assert!(false),
        OP_4b_0 => {
            bus.read(cpu.pc); // operand
            cpu.poll_intg(ctrl);
        }
        OP_4b_1 => {
            cpu.a = CPU::lsr(cpu.a & bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_4b_2 => assert!(false),
        OP_4b_3 => assert!(false),
        OP_4b_4 => assert!(false),
        OP_4b_5 => assert!(false),
        OP_4b_6 => assert!(false),
        OP_4b_7 => assert!(false),
        OP_4c_0 => {
            bus.read(cpu.pc); // low byte of target address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of target address
            cpu.poll_intg(ctrl);
        }
        OP_4c_2 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_4c_3 => assert!(false),
        OP_4c_4 => assert!(false),
        OP_4c_5 => assert!(false),
        OP_4c_6 => assert!(false),
        OP_4c_7 => assert!(false),
        OP_4d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4d_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_4d_3 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_4d_4 => assert!(false),
        OP_4d_5 => assert!(false),
        OP_4d_6 => assert!(false),
        OP_4d_7 => assert!(false),
        OP_4e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4e_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_4e_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_4e_4 => {
            let data = CPU::lsr(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_4e_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_4e_6 => assert!(false),
        OP_4e_7 => assert!(false),
        OP_4f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_4f_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_4f_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_4f_4 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_4f_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_4f_6 => assert!(false),
        OP_4f_7 => assert!(false),
        OP_50_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_50_1 => {
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if cpu.flags.v() {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_50_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_50_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_50_4 => assert!(false),
        OP_50_5 => assert!(false),
        OP_50_6 => assert!(false),
        OP_50_7 => assert!(false),
        OP_51_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_51_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_51_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_51_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_51_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_51_5 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_51_6 => assert!(false),
        OP_51_7 => assert!(false),
        OP_52_0 => {
            bus.read(cpu.pc);
        }
        OP_52_1 => {
            bus.read(0xffff);
        }
        OP_52_2 => {
            bus.read(0xfffe);
        }
        OP_52_3 => {
            bus.read(0xfffe);
        }
        OP_52_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_52_5 => {
            cpu.op_cycle -= 1;
        }
        OP_52_6 => assert!(false),
        OP_52_7 => assert!(false),
        OP_53_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_53_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_53_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_53_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_53_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_53_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_53_6 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_53_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_54_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_54_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_54_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_54_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_54_4 => assert!(false),
        OP_54_5 => assert!(false),
        OP_54_6 => assert!(false),
        OP_54_7 => assert!(false),
        OP_55_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_55_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_55_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_55_3 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_55_4 => assert!(false),
        OP_55_5 => assert!(false),
        OP_55_6 => assert!(false),
        OP_55_7 => assert!(false),
        OP_56_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_56_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_56_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_56_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_56_4 => {
            let data = CPU::lsr(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_56_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_56_6 => assert!(false),
        OP_56_7 => assert!(false),
        OP_57_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_57_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_57_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_57_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_57_4 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_57_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_57_6 => assert!(false),
        OP_57_7 => assert!(false),
        OP_58_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_58_1 => {
            cpu.flags.update_i(false);
            cpu.fetch(bus, ctrl);
        }
        OP_58_2 => assert!(false),
        OP_58_3 => assert!(false),
        OP_58_4 => assert!(false),
        OP_58_5 => assert!(false),
        OP_58_6 => assert!(false),
        OP_58_7 => assert!(false),
        OP_59_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_59_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_59_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_59_3 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_59_4 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_59_5 => assert!(false),
        OP_59_6 => assert!(false),
        OP_59_7 => assert!(false),
        OP_5a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_5a_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_5a_2 => assert!(false),
        OP_5a_3 => assert!(false),
        OP_5a_4 => assert!(false),
        OP_5a_5 => assert!(false),
        OP_5a_6 => assert!(false),
        OP_5a_7 => assert!(false),
        OP_5b_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5b_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5b_2 => {
            let idx = cpu.y;

            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_5b_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_5b_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_5b_5 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_5b_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_5b_7 => assert!(false),
        OP_5c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5c_2 => {
            let idx = cpu.x;

            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_5c_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_5c_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_5c_5 => assert!(false),
        OP_5c_6 => assert!(false),
        OP_5c_7 => assert!(false),
        OP_5d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5d_2 => {
            let idx = cpu.x;

            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_5d_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_5d_4 => {
            CPU::eor(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_5d_5 => assert!(false),
        OP_5d_6 => assert!(false),
        OP_5d_7 => assert!(false),
        OP_5e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5e_2 => {
            let idx = cpu.x;

            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_5e_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_5e_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_5e_5 => {
            let data = CPU::lsr(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_5e_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_5e_7 => assert!(false),
        OP_5f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_5f_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_5f_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_5f_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_5f_5 => {
            let data = CPU::sre(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_5f_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_5f_7 => assert!(false),
        OP_60_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_60_1 => {
            cpu.read_sp(bus); // dummy read
        }
        OP_60_2 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.read_sp(bus); // low byte of return address
        }
        OP_60_3 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.vector = bus.data;
            cpu.read_sp(bus); // high byte of return address
        }
        OP_60_4 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            bus.read(cpu.pc); // dummy read
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_60_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_60_6 => assert!(false),
        OP_60_7 => assert!(false),
        OP_61_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_61_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_61_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_61_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_61_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_61_5 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_61_6 => assert!(false),
        OP_61_7 => assert!(false),
        OP_62_0 => {
            bus.read(cpu.pc);
        }
        OP_62_1 => {
            bus.read(0xffff);
        }
        OP_62_2 => {
            bus.read(0xfffe);
        }
        OP_62_3 => {
            bus.read(0xfffe);
        }
        OP_62_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_62_5 => {
            cpu.op_cycle -= 1;
        }
        OP_62_6 => assert!(false),
        OP_62_7 => assert!(false),
        OP_63_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_63_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_63_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_63_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_63_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_63_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_63_6 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_63_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_64_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_64_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_64_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_64_3 => assert!(false),
        OP_64_4 => assert!(false),
        OP_64_5 => assert!(false),
        OP_64_6 => assert!(false),
        OP_64_7 => assert!(false),
        OP_65_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_65_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_65_2 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_65_3 => assert!(false),
        OP_65_4 => assert!(false),
        OP_65_5 => assert!(false),
        OP_65_6 => assert!(false),
        OP_65_7 => assert!(false),
        OP_66_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_66_1 => {
            bus.read(bus.data); // operand
        }
        OP_66_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_66_3 => {
            let data = CPU::ror(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_66_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_66_5 => assert!(false),
        OP_66_6 => assert!(false),
        OP_66_7 => assert!(false),
        OP_67_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_67_1 => {
            bus.read(bus.data); // operand
        }
        OP_67_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_67_3 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_67_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_67_5 => assert!(false),
        OP_67_6 => assert!(false),
        OP_67_7 => assert!(false),
        OP_68_0 => {
            bus.read(cpu.pc); // dummy read
        }
        OP_68_1 => {
            cpu.read_sp(bus); // dummy read
        }
        OP_68_2 => {
            cpu.sp = cpu.sp.wrapping_add(1) & 0xff;
            cpu.read_sp(bus); // data
            cpu.poll_intg(ctrl);
        }
        OP_68_3 => {
            cpu.a = bus.data & 0xff;
            cpu.flags.set_nz(cpu.a);
            cpu.fetch(bus, ctrl);
        }
        OP_68_4 => assert!(false),
        OP_68_5 => assert!(false),
        OP_68_6 => assert!(false),
        OP_68_7 => assert!(false),
        OP_69_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_69_1 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_69_2 => assert!(false),
        OP_69_3 => assert!(false),
        OP_69_4 => assert!(false),
        OP_69_5 => assert!(false),
        OP_69_6 => assert!(false),
        OP_69_7 => assert!(false),
        OP_6a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_6a_1 => {
            cpu.a = CPU::ror(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_6a_2 => assert!(false),
        OP_6a_3 => assert!(false),
        OP_6a_4 => assert!(false),
        OP_6a_5 => assert!(false),
        OP_6a_6 => assert!(false),
        OP_6a_7 => assert!(false),
        OP_6b_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_6b_1 => {
            CPU::arr(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_6b_2 => assert!(false),
        OP_6b_3 => assert!(false),
        OP_6b_4 => assert!(false),
        OP_6b_5 => assert!(false),
        OP_6b_6 => assert!(false),
        OP_6b_7 => assert!(false),
        OP_6c_0 => {
            bus.read(cpu.pc); // low byte of pointer address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of pointer address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6c_2 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(cpu.vector); // low byte of target address
        }
        OP_6c_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of target address
            cpu.vector = bus.data;
            cpu.poll_intg(ctrl);
        }
        OP_6c_4 => {
            cpu.pc = (bus.data).wrapping_shl(8) | cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_6c_5 => assert!(false),
        OP_6c_6 => assert!(false),
        OP_6c_7 => assert!(false),
        OP_6d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6d_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_6d_3 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_6d_4 => assert!(false),
        OP_6d_5 => assert!(false),
        OP_6d_6 => assert!(false),
        OP_6d_7 => assert!(false),
        OP_6e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6e_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_6e_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_6e_4 => {
            let data = CPU::ror(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_6e_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_6e_6 => assert!(false),
        OP_6e_7 => assert!(false),
        OP_6f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_6f_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_6f_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_6f_4 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_6f_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_6f_6 => assert!(false),
        OP_6f_7 => assert!(false),
        OP_70_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_70_1 => {
            let take = cpu.flags.v();
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !take {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_70_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_70_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_70_4 => assert!(false),
        OP_70_5 => assert!(false),
        OP_70_6 => assert!(false),
        OP_70_7 => assert!(false),
        OP_71_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_71_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_71_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_71_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_71_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_71_5 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_71_6 => assert!(false),
        OP_71_7 => assert!(false),
        OP_72_0 => {
            bus.read(cpu.pc);
        }
        OP_72_1 => {
            bus.read(0xffff);
        }
        OP_72_2 => {
            bus.read(0xfffe);
        }
        OP_72_3 => {
            bus.read(0xfffe);
        }
        OP_72_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_72_5 => {
            cpu.op_cycle -= 1;
        }
        OP_72_6 => assert!(false),
        OP_72_7 => assert!(false),
        OP_73_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_73_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_73_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_73_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_73_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_73_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_73_6 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_73_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_74_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_74_1 => {
            let idx = cpu.x;

            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_74_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_74_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_74_4 => assert!(false),
        OP_74_5 => assert!(false),
        OP_74_6 => assert!(false),
        OP_74_7 => assert!(false),
        OP_75_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_75_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_75_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_75_3 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_75_4 => assert!(false),
        OP_75_5 => assert!(false),
        OP_75_6 => assert!(false),
        OP_75_7 => assert!(false),
        OP_76_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_76_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_76_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_76_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_76_4 => {
            let data = CPU::ror(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_76_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_76_6 => assert!(false),
        OP_76_7 => assert!(false),
        OP_77_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_77_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_77_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_77_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_77_4 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_77_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_77_6 => assert!(false),
        OP_77_7 => assert!(false),
        OP_78_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_78_1 => {
            cpu.flags.update_i(true);
            cpu.fetch(bus, ctrl);
        }
        OP_78_2 => assert!(false),
        OP_78_3 => assert!(false),
        OP_78_4 => assert!(false),
        OP_78_5 => assert!(false),
        OP_78_6 => assert!(false),
        OP_78_7 => assert!(false),
        OP_79_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_79_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_79_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_79_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_79_4 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_79_5 => assert!(false),
        OP_79_6 => assert!(false),
        OP_79_7 => assert!(false),
        OP_7a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_7a_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_7a_2 => assert!(false),
        OP_7a_3 => assert!(false),
        OP_7a_4 => assert!(false),
        OP_7a_5 => assert!(false),
        OP_7a_6 => assert!(false),
        OP_7a_7 => assert!(false),
        OP_7b_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7b_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7b_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_7b_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_7b_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_7b_5 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_7b_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_7b_7 => assert!(false),
        OP_7c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7c_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_7c_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_7c_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_7c_5 => assert!(false),
        OP_7c_6 => assert!(false),
        OP_7c_7 => assert!(false),
        OP_7d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7d_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_7d_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_7d_4 => {
            CPU::adc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_7d_5 => assert!(false),
        OP_7d_6 => assert!(false),
        OP_7d_7 => assert!(false),
        OP_7e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7e_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_7e_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_7e_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_7e_5 => {
            let data = CPU::ror(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_7e_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_7e_7 => assert!(false),
        OP_7f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_7f_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_7f_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_7f_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_7f_5 => {
            let data = CPU::rra(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_7f_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_7f_7 => assert!(false),
        OP_80_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_80_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_80_2 => assert!(false),
        OP_80_3 => assert!(false),
        OP_80_4 => assert!(false),
        OP_80_5 => assert!(false),
        OP_80_6 => assert!(false),
        OP_80_7 => assert!(false),
        OP_81_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_81_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_81_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_81_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_81_4 => {
            let src = cpu.a;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_81_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_81_6 => assert!(false),
        OP_81_7 => assert!(false),
        OP_82_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_82_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_82_2 => assert!(false),
        OP_82_3 => assert!(false),
        OP_82_4 => assert!(false),
        OP_82_5 => assert!(false),
        OP_82_6 => assert!(false),
        OP_82_7 => assert!(false),
        OP_83_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_83_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_83_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_83_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_83_4 => {
            let src = cpu.a & cpu.x;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_83_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_83_6 => assert!(false),
        OP_83_7 => assert!(false),
        OP_84_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_84_1 => {
            let src = cpu.y;
            bus.write(bus.data, src);
            cpu.poll_intg(ctrl);
        }
        OP_84_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_84_3 => assert!(false),
        OP_84_4 => assert!(false),
        OP_84_5 => assert!(false),
        OP_84_6 => assert!(false),
        OP_84_7 => assert!(false),
        OP_85_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_85_1 => {
            let src = cpu.a;
            bus.write(bus.data, src);
            cpu.poll_intg(ctrl);
        }
        OP_85_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_85_3 => assert!(false),
        OP_85_4 => assert!(false),
        OP_85_5 => assert!(false),
        OP_85_6 => assert!(false),
        OP_85_7 => assert!(false),
        OP_86_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_86_1 => {
            let src = cpu.x;
            bus.write(bus.data, src);
            cpu.poll_intg(ctrl);
        }
        OP_86_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_86_3 => assert!(false),
        OP_86_4 => assert!(false),
        OP_86_5 => assert!(false),
        OP_86_6 => assert!(false),
        OP_86_7 => assert!(false),
        OP_87_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_87_1 => {
            let src = cpu.a & cpu.x;
            bus.write(bus.data, src);
            cpu.poll_intg(ctrl);
        }
        OP_87_2 => {
            cpu.fetch(bus, ctrl);
        }
        OP_87_3 => assert!(false),
        OP_87_4 => assert!(false),
        OP_87_5 => assert!(false),
        OP_87_6 => assert!(false),
        OP_87_7 => assert!(false),
        OP_88_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_88_1 => {
            cpu.y = CPU::dec(cpu.y, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_88_2 => assert!(false),
        OP_88_3 => assert!(false),
        OP_88_4 => assert!(false),
        OP_88_5 => assert!(false),
        OP_88_6 => assert!(false),
        OP_88_7 => assert!(false),
        OP_89_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_89_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_89_2 => assert!(false),
        OP_89_3 => assert!(false),
        OP_89_4 => assert!(false),
        OP_89_5 => assert!(false),
        OP_89_6 => assert!(false),
        OP_89_7 => assert!(false),
        OP_8a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_8a_1 => {
            CPU::lda(cpu.x, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_8a_2 => assert!(false),
        OP_8a_3 => assert!(false),
        OP_8a_4 => assert!(false),
        OP_8a_5 => assert!(false),
        OP_8a_6 => assert!(false),
        OP_8a_7 => assert!(false),
        OP_8b_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_8b_1 => {
            CPU::xaa(bus.data, cpu, bus, ctrl);
            cpu.fetch(bus, ctrl);
        }
        OP_8b_2 => assert!(false),
        OP_8b_3 => assert!(false),
        OP_8b_4 => assert!(false),
        OP_8b_5 => assert!(false),
        OP_8b_6 => assert!(false),
        OP_8b_7 => assert!(false),
        OP_8c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8c_2 => {
            let src = cpu.y;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src);
            cpu.poll_intg(ctrl);
        }
        OP_8c_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_8c_4 => assert!(false),
        OP_8c_5 => assert!(false),
        OP_8c_6 => assert!(false),
        OP_8c_7 => assert!(false),
        OP_8d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8d_2 => {
            let src = cpu.a;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src);
            cpu.poll_intg(ctrl);
        }
        OP_8d_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_8d_4 => assert!(false),
        OP_8d_5 => assert!(false),
        OP_8d_6 => assert!(false),
        OP_8d_7 => assert!(false),
        OP_8e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8e_2 => {
            let src = cpu.x;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src);
            cpu.poll_intg(ctrl);
        }
        OP_8e_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_8e_4 => assert!(false),
        OP_8e_5 => assert!(false),
        OP_8e_6 => assert!(false),
        OP_8e_7 => assert!(false),
        OP_8f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_8f_2 => {
            let src = cpu.a & cpu.x;
            bus.write((bus.data).wrapping_shl(8) | cpu.vector, src);
            cpu.poll_intg(ctrl);
        }
        OP_8f_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_8f_4 => assert!(false),
        OP_8f_5 => assert!(false),
        OP_8f_6 => assert!(false),
        OP_8f_7 => assert!(false),
        OP_90_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_90_1 => {
            let take = !cpu.flags.c();
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !take {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_90_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_90_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_90_4 => assert!(false),
        OP_90_5 => assert!(false),
        OP_90_6 => assert!(false),
        OP_90_7 => assert!(false),
        OP_91_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_91_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_91_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_91_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_91_4 => {
            let src = cpu.a;
            bus.write(cpu.vector.wrapping_add(cpu.y), src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_91_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_91_6 => assert!(false),
        OP_91_7 => assert!(false),
        OP_92_0 => {
            bus.read(cpu.pc);
        }
        OP_92_1 => {
            bus.read(0xffff);
        }
        OP_92_2 => {
            bus.read(0xfffe);
        }
        OP_92_3 => {
            bus.read(0xfffe);
        }
        OP_92_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_92_5 => assert!(false),
        OP_92_6 => assert!(false),
        OP_92_7 => assert!(false),
        OP_93_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_93_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_93_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_93_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_93_4 => {
            CPU::unstable_high_byte(|c| c.a & c.x, cpu.y, cpu, bus, ctrl);
            cpu.poll_intg(ctrl);
        }
        OP_93_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_93_6 => assert!(false),
        OP_93_7 => assert!(false),
        OP_94_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_94_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_94_2 => {
            let src = cpu.y;
            bus.write(cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_94_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_94_4 => assert!(false),
        OP_94_5 => assert!(false),
        OP_94_6 => assert!(false),
        OP_94_7 => assert!(false),
        OP_95_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_95_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_95_2 => {
            let src = cpu.a;
            bus.write(cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_95_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_95_4 => assert!(false),
        OP_95_5 => assert!(false),
        OP_95_6 => assert!(false),
        OP_95_7 => assert!(false),
        OP_96_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_96_1 => {
            let idx = cpu.y;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_96_2 => {
            let src = cpu.x;
            bus.write(cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_96_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_96_4 => assert!(false),
        OP_96_5 => assert!(false),
        OP_96_6 => assert!(false),
        OP_96_7 => assert!(false),
        OP_97_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_97_1 => {
            let idx = cpu.y;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_97_2 => {
            let src = cpu.a & cpu.x;
            bus.write(cpu.vector, src); // operand
            cpu.poll_intg(ctrl);
        }
        OP_97_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_97_4 => assert!(false),
        OP_97_5 => assert!(false),
        OP_97_6 => assert!(false),
        OP_97_7 => assert!(false),
        OP_98_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_98_1 => {
            CPU::lda(cpu.y, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_98_2 => assert!(false),
        OP_98_3 => assert!(false),
        OP_98_4 => assert!(false),
        OP_98_5 => assert!(false),
        OP_98_6 => assert!(false),
        OP_98_7 => assert!(false),
        OP_99_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_99_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_99_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_99_3 => {
            let idx = cpu.y;
            let src = cpu.a;
            bus.write(cpu.vector.wrapping_add(idx), src);
            cpu.poll_intg(ctrl);
        }
        OP_99_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_99_5 => assert!(false),
        OP_99_6 => assert!(false),
        OP_99_7 => assert!(false),
        OP_9a_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_9a_1 => {
            cpu.sp = cpu.x;
            cpu.fetch(bus, ctrl);
        }
        OP_9a_2 => assert!(false),
        OP_9a_3 => assert!(false),
        OP_9a_4 => assert!(false),
        OP_9a_5 => assert!(false),
        OP_9a_6 => assert!(false),
        OP_9a_7 => assert!(false),
        OP_9b_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9b_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9b_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_9b_3 => {
            let sp = cpu.a & cpu.x;
            CPU::unstable_high_byte(|_| sp, cpu.y, cpu, bus, ctrl);
            cpu.poll_intg(ctrl);
        }
        OP_9b_4 => {
            cpu.sp = cpu.a & cpu.x;
            cpu.fetch(bus, ctrl);
        }
        OP_9b_5 => assert!(false),
        OP_9b_6 => assert!(false),
        OP_9b_7 => assert!(false),
        OP_9c_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9c_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9c_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_9c_3 => {
            CPU::unstable_high_byte(|c| c.y, cpu.x, cpu, bus, ctrl);
            cpu.poll_intg(ctrl);
        }
        OP_9c_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_9c_5 => assert!(false),
        OP_9c_6 => assert!(false),
        OP_9c_7 => assert!(false),
        OP_9d_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9d_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9d_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_9d_3 => {
            let idx = cpu.x;
            let src = cpu.a;
            bus.write(cpu.vector.wrapping_add(idx), src);
            cpu.poll_intg(ctrl);
        }
        OP_9d_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_9d_5 => assert!(false),
        OP_9d_6 => assert!(false),
        OP_9d_7 => assert!(false),
        OP_9e_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9e_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9e_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_9e_3 => {
            CPU::unstable_high_byte(|c| c.x, cpu.y, cpu, bus, ctrl);
            cpu.poll_intg(ctrl);
        }
        OP_9e_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_9e_5 => assert!(false),
        OP_9e_6 => assert!(false),
        OP_9e_7 => assert!(false),
        OP_9f_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9f_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_9f_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_9f_3 => {
            CPU::unstable_high_byte(|c| c.a, cpu.y, cpu, bus, ctrl);
            cpu.poll_intg(ctrl);
        }
        OP_9f_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_9f_5 => assert!(false),
        OP_9f_6 => assert!(false),
        OP_9f_7 => assert!(false),
        OP_a0_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_a0_1 => {
            CPU::ldy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a0_2 => assert!(false),
        OP_a0_3 => assert!(false),
        OP_a0_4 => assert!(false),
        OP_a0_5 => assert!(false),
        OP_a0_6 => assert!(false),
        OP_a0_7 => assert!(false),
        OP_a1_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a1_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_a1_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_a1_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_a1_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a1_5 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a1_6 => assert!(false),
        OP_a1_7 => assert!(false),
        OP_a2_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_a2_1 => {
            CPU::ldx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a2_2 => assert!(false),
        OP_a2_3 => assert!(false),
        OP_a2_4 => assert!(false),
        OP_a2_5 => assert!(false),
        OP_a2_6 => assert!(false),
        OP_a2_7 => assert!(false),
        OP_a3_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a3_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_a3_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_a3_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_a3_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a3_5 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a3_6 => assert!(false),
        OP_a3_7 => assert!(false),
        OP_a4_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a4_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a4_2 => {
            CPU::ldy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a4_3 => assert!(false),
        OP_a4_4 => assert!(false),
        OP_a4_5 => assert!(false),
        OP_a4_6 => assert!(false),
        OP_a4_7 => assert!(false),
        OP_a5_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a5_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a5_2 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a5_3 => assert!(false),
        OP_a5_4 => assert!(false),
        OP_a5_5 => assert!(false),
        OP_a5_6 => assert!(false),
        OP_a5_7 => assert!(false),
        OP_a6_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a6_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a6_2 => {
            CPU::ldx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a6_3 => assert!(false),
        OP_a6_4 => assert!(false),
        OP_a6_5 => assert!(false),
        OP_a6_6 => assert!(false),
        OP_a6_7 => assert!(false),
        OP_a7_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_a7_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_a7_2 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a7_3 => assert!(false),
        OP_a7_4 => assert!(false),
        OP_a7_5 => assert!(false),
        OP_a7_6 => assert!(false),
        OP_a7_7 => assert!(false),
        OP_a8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_a8_1 => {
            CPU::ldy(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a8_2 => assert!(false),
        OP_a8_3 => assert!(false),
        OP_a8_4 => assert!(false),
        OP_a8_5 => assert!(false),
        OP_a8_6 => assert!(false),
        OP_a8_7 => assert!(false),
        OP_a9_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_a9_1 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_a9_2 => assert!(false),
        OP_a9_3 => assert!(false),
        OP_a9_4 => assert!(false),
        OP_a9_5 => assert!(false),
        OP_a9_6 => assert!(false),
        OP_a9_7 => assert!(false),
        OP_aa_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_aa_1 => {
            CPU::ldx(cpu.a, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_aa_2 => assert!(false),
        OP_aa_3 => assert!(false),
        OP_aa_4 => assert!(false),
        OP_aa_5 => assert!(false),
        OP_aa_6 => assert!(false),
        OP_aa_7 => assert!(false),
        OP_ab_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_ab_1 => {
            CPU::lax((cpu.a | 0xee) & bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ab_2 => assert!(false),
        OP_ab_3 => assert!(false),
        OP_ab_4 => assert!(false),
        OP_ab_5 => assert!(false),
        OP_ab_6 => assert!(false),
        OP_ab_7 => assert!(false),
        OP_ac_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ac_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ac_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_ac_3 => {
            CPU::ldy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ac_4 => assert!(false),
        OP_ac_5 => assert!(false),
        OP_ac_6 => assert!(false),
        OP_ac_7 => assert!(false),
        OP_ad_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ad_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ad_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_ad_3 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ad_4 => assert!(false),
        OP_ad_5 => assert!(false),
        OP_ad_6 => assert!(false),
        OP_ad_7 => assert!(false),
        OP_ae_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ae_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ae_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_ae_3 => {
            CPU::ldx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ae_4 => assert!(false),
        OP_ae_5 => assert!(false),
        OP_ae_6 => assert!(false),
        OP_ae_7 => assert!(false),
        OP_af_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_af_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_af_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_af_3 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_af_4 => assert!(false),
        OP_af_5 => assert!(false),
        OP_af_6 => assert!(false),
        OP_af_7 => assert!(false),
        OP_b0_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_b0_1 => {
            let take = cpu.flags.c();
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !take {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_b0_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_b0_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_b0_4 => assert!(false),
        OP_b0_5 => assert!(false),
        OP_b0_6 => assert!(false),
        OP_b0_7 => assert!(false),
        OP_b1_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b1_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_b1_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_b1_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_b1_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b1_5 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b1_6 => assert!(false),
        OP_b1_7 => assert!(false),
        OP_b2_0 => {
            bus.read(cpu.pc);
        }
        OP_b2_1 => {
            bus.read(0xffff);
        }
        OP_b2_2 => {
            bus.read(0xfffe);
        }
        OP_b2_3 => {
            bus.read(0xfffe);
        }
        OP_b2_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_b2_5 => assert!(false),
        OP_b2_6 => assert!(false),
        OP_b2_7 => assert!(false),
        OP_b3_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b3_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_b3_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_b3_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_b3_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b3_5 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b3_6 => assert!(false),
        OP_b3_7 => assert!(false),
        OP_b4_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b4_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_b4_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b4_3 => {
            CPU::ldy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b4_4 => assert!(false),
        OP_b4_5 => assert!(false),
        OP_b4_6 => assert!(false),
        OP_b4_7 => assert!(false),
        OP_b5_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b5_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_b5_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b5_3 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b5_4 => assert!(false),
        OP_b5_5 => assert!(false),
        OP_b5_6 => assert!(false),
        OP_b5_7 => assert!(false),
        OP_b6_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b6_1 => {
            let idx = cpu.y;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_b6_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b6_3 => {
            CPU::ldx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b6_4 => assert!(false),
        OP_b6_5 => assert!(false),
        OP_b6_6 => assert!(false),
        OP_b6_7 => assert!(false),
        OP_b7_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b7_1 => {
            let idx = cpu.y;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_b7_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b7_3 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b7_4 => assert!(false),
        OP_b7_5 => assert!(false),
        OP_b7_6 => assert!(false),
        OP_b7_7 => assert!(false),
        OP_b8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_b8_1 => {
            cpu.flags.update_v(false);
            cpu.fetch(bus, ctrl);
        }
        OP_b8_2 => assert!(false),
        OP_b8_3 => assert!(false),
        OP_b8_4 => assert!(false),
        OP_b8_5 => assert!(false),
        OP_b8_6 => assert!(false),
        OP_b8_7 => assert!(false),
        OP_b9_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b9_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_b9_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_b9_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_b9_4 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_b9_5 => assert!(false),
        OP_b9_6 => assert!(false),
        OP_b9_7 => assert!(false),
        OP_ba_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_ba_1 => {
            CPU::ldx(cpu.sp, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ba_2 => assert!(false),
        OP_ba_3 => assert!(false),
        OP_ba_4 => assert!(false),
        OP_ba_5 => assert!(false),
        OP_ba_6 => assert!(false),
        OP_ba_7 => assert!(false),
        OP_bb_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bb_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bb_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_bb_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_bb_4 => {
            CPU::las(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_bb_5 => assert!(false),
        OP_bb_6 => assert!(false),
        OP_bb_7 => assert!(false),
        OP_bc_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bc_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bc_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_bc_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_bc_4 => {
            CPU::ldy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_bc_5 => assert!(false),
        OP_bc_6 => assert!(false),
        OP_bc_7 => assert!(false),
        OP_bd_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bd_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bd_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_bd_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_bd_4 => {
            CPU::lda(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_bd_5 => assert!(false),
        OP_bd_6 => assert!(false),
        OP_bd_7 => assert!(false),
        OP_be_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_be_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_be_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_be_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_be_4 => {
            CPU::ldx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_be_5 => assert!(false),
        OP_be_6 => assert!(false),
        OP_be_7 => assert!(false),
        OP_bf_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bf_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_bf_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_bf_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_bf_4 => {
            CPU::lax(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_bf_5 => assert!(false),
        OP_bf_6 => assert!(false),
        OP_bf_7 => assert!(false),
        OP_c0_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_c0_1 => {
            CPU::cpy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c0_2 => assert!(false),
        OP_c0_3 => assert!(false),
        OP_c0_4 => assert!(false),
        OP_c0_5 => assert!(false),
        OP_c0_6 => assert!(false),
        OP_c0_7 => assert!(false),
        OP_c1_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c1_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_c1_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_c1_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_c1_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_c1_5 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c1_6 => assert!(false),
        OP_c1_7 => assert!(false),
        OP_c2_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_c2_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_c2_2 => assert!(false),
        OP_c2_3 => assert!(false),
        OP_c2_4 => assert!(false),
        OP_c2_5 => assert!(false),
        OP_c2_6 => assert!(false),
        OP_c2_7 => assert!(false),
        OP_c3_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c3_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_c3_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_c3_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_c3_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_c3_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_c3_6 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_c3_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_c4_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c4_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_c4_2 => {
            CPU::cpy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c4_3 => assert!(false),
        OP_c4_4 => assert!(false),
        OP_c4_5 => assert!(false),
        OP_c4_6 => assert!(false),
        OP_c4_7 => assert!(false),
        OP_c5_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c5_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_c5_2 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c5_3 => assert!(false),
        OP_c5_4 => assert!(false),
        OP_c5_5 => assert!(false),
        OP_c5_6 => assert!(false),
        OP_c5_7 => assert!(false),
        OP_c6_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c6_1 => {
            bus.read(bus.data); // operand
        }
        OP_c6_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_c6_3 => {
            let data = CPU::dec(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_c6_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_c6_5 => assert!(false),
        OP_c6_6 => assert!(false),
        OP_c6_7 => assert!(false),
        OP_c7_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_c7_1 => {
            bus.read(bus.data); // operand
        }
        OP_c7_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_c7_3 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_c7_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_c7_5 => assert!(false),
        OP_c7_6 => assert!(false),
        OP_c7_7 => assert!(false),
        OP_c8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_c8_1 => {
            cpu.y = CPU::inc(cpu.y, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c8_2 => assert!(false),
        OP_c8_3 => assert!(false),
        OP_c8_4 => assert!(false),
        OP_c8_5 => assert!(false),
        OP_c8_6 => assert!(false),
        OP_c8_7 => assert!(false),
        OP_c9_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_c9_1 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_c9_2 => assert!(false),
        OP_c9_3 => assert!(false),
        OP_c9_4 => assert!(false),
        OP_c9_5 => assert!(false),
        OP_c9_6 => assert!(false),
        OP_c9_7 => assert!(false),
        OP_ca_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_ca_1 => {
            cpu.x = CPU::dec(cpu.x, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ca_2 => assert!(false),
        OP_ca_3 => assert!(false),
        OP_ca_4 => assert!(false),
        OP_ca_5 => assert!(false),
        OP_ca_6 => assert!(false),
        OP_ca_7 => assert!(false),
        OP_cb_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_cb_1 => {
            CPU::sbx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_cb_2 => assert!(false),
        OP_cb_3 => assert!(false),
        OP_cb_4 => assert!(false),
        OP_cb_5 => assert!(false),
        OP_cb_6 => assert!(false),
        OP_cb_7 => assert!(false),
        OP_cc_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cc_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cc_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_cc_3 => {
            CPU::cpy(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_cc_4 => assert!(false),
        OP_cc_5 => assert!(false),
        OP_cc_6 => assert!(false),
        OP_cc_7 => assert!(false),
        OP_cd_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cd_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cd_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_cd_3 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_cd_4 => assert!(false),
        OP_cd_5 => assert!(false),
        OP_cd_6 => assert!(false),
        OP_cd_7 => assert!(false),
        OP_ce_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ce_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ce_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_ce_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_ce_4 => {
            let data = CPU::dec(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_ce_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_ce_6 => assert!(false),
        OP_ce_7 => assert!(false),
        OP_cf_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cf_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_cf_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_cf_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_cf_4 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_cf_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_cf_6 => assert!(false),
        OP_cf_7 => assert!(false),
        OP_d0_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_d0_1 => {
            let take = !cpu.flags.z();
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !take {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_d0_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_d0_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_d0_4 => assert!(false),
        OP_d0_5 => assert!(false),
        OP_d0_6 => assert!(false),
        OP_d0_7 => assert!(false),
        OP_d1_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d1_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_d1_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_d1_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_d1_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_d1_5 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_d1_6 => assert!(false),
        OP_d1_7 => assert!(false),
        OP_d2_0 => {
            bus.read(cpu.pc);
        }
        OP_d2_1 => {
            bus.read(0xffff);
        }
        OP_d2_2 => {
            bus.read(0xfffe);
        }
        OP_d2_3 => {
            bus.read(0xfffe);
        }
        OP_d2_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_d2_5 => assert!(false),
        OP_d2_6 => assert!(false),
        OP_d2_7 => assert!(false),
        OP_d3_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d3_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_d3_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_d3_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_d3_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_d3_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_d3_6 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_d3_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_d4_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d4_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_d4_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_d4_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_d4_4 => assert!(false),
        OP_d4_5 => assert!(false),
        OP_d4_6 => assert!(false),
        OP_d4_7 => assert!(false),
        OP_d5_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d5_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_d5_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_d5_3 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_d5_4 => assert!(false),
        OP_d5_5 => assert!(false),
        OP_d5_6 => assert!(false),
        OP_d5_7 => assert!(false),
        OP_d6_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d6_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_d6_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_d6_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_d6_4 => {
            let data = CPU::dec(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_d6_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_d6_6 => assert!(false),
        OP_d6_7 => assert!(false),
        OP_d7_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d7_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_d7_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_d7_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_d7_4 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_d7_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_d7_6 => assert!(false),
        OP_d7_7 => assert!(false),
        OP_d8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_d8_1 => {
            cpu.flags.update_d(false);
            cpu.fetch(bus, ctrl);
        }
        OP_d8_2 => assert!(false),
        OP_d8_3 => assert!(false),
        OP_d8_4 => assert!(false),
        OP_d8_5 => assert!(false),
        OP_d8_6 => assert!(false),
        OP_d8_7 => assert!(false),
        OP_d9_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d9_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_d9_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_d9_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_d9_4 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_d9_5 => assert!(false),
        OP_d9_6 => assert!(false),
        OP_d9_7 => assert!(false),
        OP_da_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_da_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_da_2 => assert!(false),
        OP_da_3 => assert!(false),
        OP_da_4 => assert!(false),
        OP_da_5 => assert!(false),
        OP_da_6 => assert!(false),
        OP_da_7 => assert!(false),
        OP_db_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_db_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_db_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_db_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_db_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_db_5 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_db_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_db_7 => assert!(false),
        OP_dc_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_dc_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_dc_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_dc_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_dc_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_dc_5 => assert!(false),
        OP_dc_6 => assert!(false),
        OP_dc_7 => assert!(false),
        OP_dd_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_dd_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_dd_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_dd_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_dd_4 => {
            CPU::cmp(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_dd_5 => assert!(false),
        OP_dd_6 => assert!(false),
        OP_dd_7 => assert!(false),
        OP_de_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_de_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_de_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_de_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_de_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_de_5 => {
            let data = CPU::dec(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_de_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_de_7 => assert!(false),
        OP_df_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_df_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_df_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_df_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_df_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_df_5 => {
            let data = CPU::dcp(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_df_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_df_7 => assert!(false),
        OP_e0_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_e0_1 => {
            CPU::cpx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e0_2 => assert!(false),
        OP_e0_3 => assert!(false),
        OP_e0_4 => assert!(false),
        OP_e0_5 => assert!(false),
        OP_e0_6 => assert!(false),
        OP_e0_7 => assert!(false),
        OP_e1_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e1_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_e1_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_e1_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_e1_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_e1_5 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e1_6 => assert!(false),
        OP_e1_7 => assert!(false),
        OP_e2_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_e2_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_e2_2 => assert!(false),
        OP_e2_3 => assert!(false),
        OP_e2_4 => assert!(false),
        OP_e2_5 => assert!(false),
        OP_e2_6 => assert!(false),
        OP_e2_7 => assert!(false),
        OP_e3_0 => {
            bus.read(cpu.pc); // base zero-page pointer to address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e3_1 => {
            cpu.vector = add_without_carry(bus.data, cpu.x);
            bus.read(bus.data); // dummy read
        }
        OP_e3_2 => {
            bus.read(cpu.vector); // low byte of address
        }
        OP_e3_3 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of address
            cpu.vector = bus.data;
        }
        OP_e3_4 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_e3_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_e3_6 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_e3_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_e4_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e4_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_e4_2 => {
            CPU::cpx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e4_3 => assert!(false),
        OP_e4_4 => assert!(false),
        OP_e4_5 => assert!(false),
        OP_e4_6 => assert!(false),
        OP_e4_7 => assert!(false),
        OP_e5_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e5_1 => {
            bus.read(bus.data); // operand
            cpu.poll_intg(ctrl);
        }
        OP_e5_2 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e5_3 => assert!(false),
        OP_e5_4 => assert!(false),
        OP_e5_5 => assert!(false),
        OP_e5_6 => assert!(false),
        OP_e5_7 => assert!(false),
        OP_e6_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e6_1 => {
            bus.read(bus.data); // operand
        }
        OP_e6_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_e6_3 => {
            let data = CPU::inc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_e6_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_e6_5 => assert!(false),
        OP_e6_6 => assert!(false),
        OP_e6_7 => assert!(false),
        OP_e7_0 => {
            bus.read(cpu.pc); // zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_e7_1 => {
            bus.read(bus.data); // operand
        }
        OP_e7_2 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_e7_3 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_e7_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_e7_5 => assert!(false),
        OP_e7_6 => assert!(false),
        OP_e7_7 => assert!(false),
        OP_e8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_e8_1 => {
            cpu.x = CPU::inc(cpu.x, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e8_2 => assert!(false),
        OP_e8_3 => assert!(false),
        OP_e8_4 => assert!(false),
        OP_e8_5 => assert!(false),
        OP_e8_6 => assert!(false),
        OP_e8_7 => assert!(false),
        OP_e9_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_e9_1 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_e9_2 => assert!(false),
        OP_e9_3 => assert!(false),
        OP_e9_4 => assert!(false),
        OP_e9_5 => assert!(false),
        OP_e9_6 => assert!(false),
        OP_e9_7 => assert!(false),
        OP_ea_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_ea_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_ea_2 => assert!(false),
        OP_ea_3 => assert!(false),
        OP_ea_4 => assert!(false),
        OP_ea_5 => assert!(false),
        OP_ea_6 => assert!(false),
        OP_ea_7 => assert!(false),
        OP_eb_0 => {
            bus.read(cpu.pc); // operand
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_eb_1 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_eb_2 => assert!(false),
        OP_eb_3 => assert!(false),
        OP_eb_4 => assert!(false),
        OP_eb_5 => assert!(false),
        OP_eb_6 => assert!(false),
        OP_eb_7 => assert!(false),
        OP_ec_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ec_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ec_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_ec_3 => {
            CPU::cpx(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ec_4 => assert!(false),
        OP_ec_5 => assert!(false),
        OP_ec_6 => assert!(false),
        OP_ec_7 => assert!(false),
        OP_ed_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ed_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ed_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_ed_3 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_ed_4 => assert!(false),
        OP_ed_5 => assert!(false),
        OP_ed_6 => assert!(false),
        OP_ed_7 => assert!(false),
        OP_ee_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ee_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ee_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_ee_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_ee_4 => {
            let data = CPU::inc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_ee_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_ee_6 => assert!(false),
        OP_ee_7 => assert!(false),
        OP_ef_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ef_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ef_2 => {
            bus.read((bus.data).wrapping_shl(8) | cpu.vector); // operand
        }
        OP_ef_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_ef_4 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_ef_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_ef_6 => assert!(false),
        OP_ef_7 => assert!(false),
        OP_f0_0 => {
            bus.read(cpu.pc); // offset
            cpu.pc = cpu.pc.wrapping_add(1);
            cpu.poll_intg(ctrl);
        }
        OP_f0_1 => {
            let take = cpu.flags.z();
            cpu.vector = cpu.pc.wrapping_add((bus.data as i8) as u32);
            bus.read(cpu.pc); // dummy read
            if !take {
                cpu.fetch(bus, ctrl);
            }
        }
        OP_f0_2 => {
            bus.read(cpu.pc & 0xff00 | cpu.vector & 0xff); // dummy read
            if cpu.pc & 0xff00 == cpu.vector & 0xff00 {
                cpu.pc = cpu.vector;
                cpu.fetch(bus, ctrl);
            } else {
                cpu.poll_intg(ctrl);
            }
        }
        OP_f0_3 => {
            cpu.pc = cpu.vector;
            cpu.fetch(bus, ctrl);
        }
        OP_f0_4 => assert!(false),
        OP_f0_5 => assert!(false),
        OP_f0_6 => assert!(false),
        OP_f0_7 => assert!(false),
        OP_f1_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f1_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_f1_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_f1_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(cpu.y);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
            }
        }
        OP_f1_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_f1_5 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_f1_6 => assert!(false),
        OP_f1_7 => assert!(false),
        OP_f2_0 => {
            bus.read(cpu.pc);
        }
        OP_f2_1 => {
            bus.read(0xffff);
        }
        OP_f2_2 => {
            bus.read(0xfffe);
        }
        OP_f2_3 => {
            bus.read(0xfffe);
        }
        OP_f2_4 => {
            bus.read(0xffff);
            if ctrl.res {
                ctrl.sync = true;
            }
        }
        OP_f2_5 => assert!(false),
        OP_f2_6 => assert!(false),
        OP_f2_7 => assert!(false),
        OP_f3_0 => {
            bus.read(cpu.pc); // zero-page pointer to base address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f3_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.vector); // low byte of base address
        }
        OP_f3_2 => {
            bus.read(add_without_carry(cpu.vector, 1)); // high byte of base address
            cpu.vector = bus.data;
        }
        OP_f3_3 => {
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, cpu.y)); // dummy read
        }
        OP_f3_4 => {
            bus.read(cpu.vector.wrapping_add(cpu.y)); // operand
        }
        OP_f3_5 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_f3_6 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_f3_7 => {
            cpu.fetch(bus, ctrl);
        }
        OP_f4_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f4_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_f4_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_f4_3 => {
            cpu.fetch(bus, ctrl);
        }
        OP_f4_4 => assert!(false),
        OP_f4_5 => assert!(false),
        OP_f4_6 => assert!(false),
        OP_f4_7 => assert!(false),
        OP_f5_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f5_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_f5_2 => {
            bus.read(cpu.vector); // operand
            cpu.poll_intg(ctrl);
        }
        OP_f5_3 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_f5_4 => assert!(false),
        OP_f5_5 => assert!(false),
        OP_f5_6 => assert!(false),
        OP_f5_7 => assert!(false),
        OP_f6_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f6_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_f6_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_f6_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_f6_4 => {
            let data = CPU::inc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_f6_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_f6_6 => assert!(false),
        OP_f6_7 => assert!(false),
        OP_f7_0 => {
            bus.read(cpu.pc); // base zero-page address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f7_1 => {
            let idx = cpu.x;
            cpu.vector = add_without_carry(bus.data, idx);
            bus.read(bus.data); // dummy read
        }
        OP_f7_2 => {
            bus.read(cpu.vector); // operand
        }
        OP_f7_3 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_f7_4 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_f7_5 => {
            cpu.fetch(bus, ctrl);
        }
        OP_f7_6 => assert!(false),
        OP_f7_7 => assert!(false),
        OP_f8_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_f8_1 => {
            cpu.flags.update_d(true);
            cpu.fetch(bus, ctrl);
        }
        OP_f8_2 => assert!(false),
        OP_f8_3 => assert!(false),
        OP_f8_4 => assert!(false),
        OP_f8_5 => assert!(false),
        OP_f8_6 => assert!(false),
        OP_f8_7 => assert!(false),
        OP_f9_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f9_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_f9_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_f9_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_f9_4 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_f9_5 => assert!(false),
        OP_f9_6 => assert!(false),
        OP_f9_7 => assert!(false),
        OP_fa_0 => {
            bus.read(cpu.pc); // dummy read
            cpu.poll_intg(ctrl);
        }
        OP_fa_1 => {
            cpu.fetch(bus, ctrl);
        }
        OP_fa_2 => assert!(false),
        OP_fa_3 => assert!(false),
        OP_fa_4 => assert!(false),
        OP_fa_5 => assert!(false),
        OP_fa_6 => assert!(false),
        OP_fa_7 => assert!(false),
        OP_fb_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fb_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fb_2 => {
            let idx = cpu.y;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_fb_3 => {
            let idx = cpu.y;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_fb_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_fb_5 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_fb_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_fb_7 => assert!(false),
        OP_fc_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fc_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fc_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_fc_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_fc_4 => {
            cpu.fetch(bus, ctrl);
        }
        OP_fc_5 => assert!(false),
        OP_fc_6 => assert!(false),
        OP_fc_7 => assert!(false),
        OP_fd_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fd_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fd_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            let addr = cpu.vector.wrapping_add(idx);
            if addr & 0xff00 == cpu.vector & 0xff00 {
                bus.read(add_without_carry(cpu.vector, idx)); // operand
                cpu.op_cycle += 1;
            } else {
                bus.read(add_without_carry(cpu.vector, idx)); // dummy read
            }
        }
        OP_fd_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
            cpu.poll_intg(ctrl);
        }
        OP_fd_4 => {
            CPU::sbc(bus.data, cpu);
            cpu.fetch(bus, ctrl);
        }
        OP_fd_5 => assert!(false),
        OP_fd_6 => assert!(false),
        OP_fd_7 => assert!(false),
        OP_fe_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fe_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_fe_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_fe_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_fe_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_fe_5 => {
            let data = CPU::inc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_fe_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_fe_7 => assert!(false),
        OP_ff_0 => {
            bus.read(cpu.pc); // low byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ff_1 => {
            cpu.vector = bus.data;
            bus.read(cpu.pc); // high byte of address
            cpu.pc = cpu.pc.wrapping_add(1);
        }
        OP_ff_2 => {
            let idx = cpu.x;
            cpu.vector |= (bus.data).wrapping_shl(8);
            bus.read(add_without_carry(cpu.vector, idx)); // dummy read
        }
        OP_ff_3 => {
            let idx = cpu.x;
            bus.read(cpu.vector.wrapping_add(idx)); // operand
        }
        OP_ff_4 => {
            bus.write(bus.addr, bus.data); // dummy write
        }
        OP_ff_5 => {
            let data = CPU::isc(bus.data, cpu);
            bus.write(bus.addr, data);
            cpu.poll_intg(ctrl);
        }
        OP_ff_6 => {
            cpu.fetch(bus, ctrl);
        }
        OP_ff_7 => assert!(false),
        _ => assert!(false),
    }
}
