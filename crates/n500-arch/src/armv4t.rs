/// Samsung N500 (2002 ARM7TDMI GSM 900/1800 baseband) platform metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamsungN500PlatformInfo {
    pub cpu_name: &'static str,
    pub clock_hz: u32,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const SAMSUNG_N500_INFO: SamsungN500PlatformInfo = SamsungN500PlatformInfo {
    cpu_name: "Samsung ARM7TDMI GSM900/1800 Baseband",
    clock_hz: 26_000_000,
    flash_base: 0x0000_0000,
    flash_bytes: 1_048_576,
    sram_base: 0x0200_0000,
    sram_bytes: 131_072,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _n500_reset
    b _n500_undef
    b _n500_swi
    b _n500_pabort
    b _n500_dabort
    nop
    b _n500_irq
    b _n500_fiq

.section .text.boot, "ax"
_n500_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_n500_undef:
_n500_swi:
_n500_pabort:
_n500_dabort:
_n500_irq:
_n500_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
