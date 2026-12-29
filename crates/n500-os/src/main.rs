#![no_std]
#![no_main]

use core::panic::PanicInfo;

use n500_arch::Arch;
use n500_drivers::audio::MonoAudio;
use n500_drivers::flash::NorFlashMmio;
use n500_drivers::gsm::GsmBand;
use n500_drivers::keypad::KeypadMatrix;
use n500_drivers::lcd::LcdController;
use n500_drivers::pmu::PmuDriver;
use n500_drivers::serial::ServiceUart;
use n500_os::N500System;

static mut SYS: N500System = N500System::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = LcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let uart = ServiceUart::new();
    let pmu = PmuDriver::new();

    let sys = unsafe { &mut *core::ptr::addr_of_mut!(SYS) };

    unsafe {
        lcd.init();
        keypad.init();
        sys.os.modem.init(GsmBand::Gsm900);
        let _ = sys.os.modem.read_sim_hardware();
    }

    let _ = sys.os.fs.load_from_flash(&flash);
    sys.boot();

    unsafe {
        lcd.flush(&sys.os.fb);
    }

    loop {
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = sys.send_key_from_server(sys.ui_caps, ke);
        }

        if let Some(byte) = unsafe { uart.read_byte() } {
            if let Some(resp) = sys.os.at.feed_byte(byte, &sys.os.modem, &sys.os.battery) {
                unsafe { uart.write_bytes(resp.as_bytes()) };
            }
        }

        unsafe {
            sys.os.battery.charging = pmu.is_charging();
        }

        sys.tick(10);

        unsafe {
            lcd.set_backlight(sys.os.timer.backlight_on);
            lcd.set_led(sys.os.fb.led);
            lcd.flush(&sys.os.fb);
            MonoAudio::flush_to_hardware(&sys.os.audio);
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
