use n500_drivers::keypad::KeyEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelEvent {
    Key(KeyEvent),
    Tick(u32),
    IncomingCall([u8; 16], u8),
    IncomingSms,
    AlarmTriggered,
    BatteryLow,
}

pub struct EventQueue<const N: usize> {
    buf: [Option<KernelEvent>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> EventQueue<N> {
    pub const fn new() -> Self {
        Self { buf: [None; N], head: 0, tail: 0, len: 0 }
    }

    pub fn push(&mut self, ev: KernelEvent) -> bool {
        if self.len >= N {
            return false;
        }
        self.buf[self.tail] = Some(ev);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<KernelEvent> {
        if self.len == 0 {
            return None;
        }
        let ev = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        ev
    }
}

impl<const N: usize> Default for EventQueue<N> {
    fn default() -> Self {
        Self::new()
    }
}
