use core::arch::asm;

/// 4 bytes write
pub fn iocsr_write_w(reg: usize, value: u32) {
    unsafe {
        asm!("iocsrwr.w {},{}", in(reg) value, in(reg) reg);
    }
}

/// 8 bytes write
pub fn iocsr_write_d(reg: usize, value: u64) {
    unsafe {
        asm!("iocsrwr.d {},{}", in(reg) value, in(reg) reg);
    }
}

/// 2 bytes write 
pub fn iocsr_write_h(reg: usize, value: u16) {
    unsafe {
        asm!("iocsrwr.h {},{}", in(reg) value as usize, in(reg) reg);
    }
}

/// 1 byte write
pub fn iocsr_write_b(reg: usize, value: u8) {
    unsafe {
        asm!("iocsrwr.b {},{}", in(reg) value as usize, in(reg) reg);
    }
}

/// 1 byte read
pub fn iocsr_read_b(reg: usize) -> u8 {
    let val: usize; 
    unsafe {
        asm!("iocsrrd.b {},{}", out(reg) val, in(reg) reg);
    }
    val as u8
}

/// 2 bytes read
pub fn iocsr_read_h(reg: usize) -> u16 {
    let val: usize;
    unsafe {
        asm!("iocsrrd.h {},{}", out(reg) val, in(reg) reg);
    }
    val as u16
}

/// 4 bytes read
pub fn iocsr_read_w(reg: usize) -> u32 {
    let val: u32;
    unsafe {
        asm!("iocsrrd.w {},{}", out(reg) val, in(reg) reg);
    }
    val
}

/// 8 bytes read
pub fn iocsr_read_d(reg: usize) -> u64 {
    let val: u64;
    unsafe {
        asm!("iocsrrd.d {},{}", out(reg) val, in(reg) reg);
    }
    val
}
