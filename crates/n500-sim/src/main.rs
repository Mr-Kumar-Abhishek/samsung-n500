//! Interactive 128×64 monochrome LCD simulator for the Samsung N500 `#![no_std]` Rust OS.

use std::io::{self, BufRead, Write};

use n500_drivers::keypad::{Key, KeyEvent};
use n500_drivers::lcd::{MonoFramebuffer, LCD_HEIGHT, LCD_WIDTH};
use n500_os::N500Os;

fn render_fb_to_string(fb: &MonoFramebuffer) -> String {
    let mut out = String::new();
    out.push_str(&format!("+[SAMSUNG N500 | LED:{}]+\n", fb.led.name()));
    let mut y = 0;
    while y < LCD_HEIGHT {
        out.push('|');
        for x in 0..LCD_WIDTH {
            let t = fb.get_pixel(x, y);
            let b = fb.get_pixel(x, y + 1);
            out.push(match (t, b) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push_str("|\n");
        y += 2;
    }
    out.push('+');
    for _ in 0..LCD_WIDTH {
        out.push('-');
    }
    out.push_str("+\n");
    out
}

fn map_char_to_key(ch: char) -> Option<KeyEvent> {
    let key = match ch {
        '0' => Key::Num0,
        '1' => Key::Num1,
        '2' => Key::Num2,
        '3' => Key::Num3,
        '4' => Key::Num4,
        '5' => Key::Num5,
        '6' => Key::Num6,
        '7' => Key::Num7,
        '8' => Key::Num8,
        '9' => Key::Num9,
        '*' => Key::Star,
        '#' => Key::Hash,
        'q' | 'Q' => Key::SoftLeft,
        'e' | 'E' => Key::SoftRight,
        'w' | 'W' => Key::Up,
        's' | 'S' => Key::Down,
        'c' | 'C' => Key::Call,
        'x' | 'X' => Key::End,
        'i' | 'I' => Key::Wap,
        'b' | 'B' => Key::Clear,
        _ => return None,
    };
    Some(KeyEvent::press(key))
}

fn run_demo() {
    let mut os = N500Os::new();
    os.boot();
    println!("=== [1] STANDBY (ANALOG CLOCK) ===");
    print!("{}", render_fb_to_string(&os.fb));

    os.handle_key(KeyEvent::press(Key::Up));
    os.render();
    println!("=== [2] STANDBY (DIGITAL CLOCK) ===");
    print!("{}", render_fb_to_string(&os.fb));

    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [3] MAIN MENU ===");
    print!("{}", render_fb_to_string(&os.fb));

    os.handle_key(KeyEvent::press(Key::Num6));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [4] SPACE DODGER GAME ===");
    print!("{}", render_fb_to_string(&os.fb));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--demo") {
        run_demo();
        return;
    }

    let mut os = N500Os::new();
    os.boot();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    println!("Samsung N500 Rust OS Simulator ('!' to quit)");
    println!("Keys: q=SoftL e=SoftR w/s=Up/Dn c=Call x=End i=WAP b=Clear 0-9 * #");

    loop {
        os.render();
        print!("{}", render_fb_to_string(&os.fb));
        print!("> ");
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let trimmed = line.trim();
        if trimmed == "!" || trimmed == "quit" {
            break;
        }
        if trimmed.is_empty() {
            os.handle_tick(1000);
            continue;
        }
        for ch in trimmed.chars() {
            if let Some(ev) = map_char_to_key(ch) {
                os.handle_key(ev);
            }
        }
        os.handle_tick(1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_renders_128x64_fb() {
        let mut os = N500Os::new();
        os.boot();
        let out = render_fb_to_string(&os.fb);
        assert!(out.contains('█') || out.contains('▀') || out.contains('▄'));
    }
}
