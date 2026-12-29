#![no_std]
#![no_main]

use core::panic::PanicInfo;

use n500_arch::Arch;
use n500_drivers::audio::MonoAudio;
use n500_drivers::flash::NorFlashMmio;
use n500_drivers::gsm::{GsmBand, GsmModem};
use n500_drivers::keypad::KeypadMatrix;
use n500_drivers::lcd::LcdController;
use n500_drivers::pmu::PmuDriver;
use n500_drivers::serial::ServiceUart;
use n500_kernel::irq::KernelEvent;
use n500_os::N500Os;

static mut KERNEL_OS: N500Os = N500Os::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = LcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let mut modem = GsmModem::new();
    let uart = ServiceUart::new();
    let pmu = PmuDriver::new();

    unsafe {
        lcd.init();
        keypad.init();
        modem.init(GsmBand::Gsm900);
        let _ = modem.read_sim_hardware();
    }

    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    let _ = os.fs.load_from_flash(&flash);
    os.boot();

    unsafe {
        lcd.flush(&os.fb);
    }

    loop {
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = os.events.push(KernelEvent::Key(ke));
        }

        if let Some(byte) = unsafe { uart.read_byte() } {
            if let Some(resp) = os.at.feed_byte(byte, &os.modem, &os.battery) {
                unsafe { uart.write_bytes(resp.as_bytes()) };
            }
        }

        unsafe {
            os.battery.charging = pmu.is_charging();
        }

        let _ = os.events.push(KernelEvent::Tick(10));
        while let Some(ev) = os.events.pop() {
            os.dispatch_event(ev);
        }

        os.render();
        unsafe {
            lcd.set_backlight(os.timer.backlight_on);
            lcd.set_led(os.fb.led);
            lcd.flush(&os.fb);
            MonoAudio::flush_to_hardware(&os.audio);
        }

        Arch::halt_wait_irq();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
