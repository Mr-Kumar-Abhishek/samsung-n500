pub const MAX_TASKS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Empty,
    Ready,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskSlot {
    pub id: u8,
    pub priority: u8,
    pub state: TaskState,
    pub runs: u32,
}

impl TaskSlot {
    pub const fn empty() -> Self {
        Self { id: 0, priority: 0, state: TaskState::Empty, runs: 0 }
    }
}

pub struct Scheduler {
    slots: [TaskSlot; MAX_TASKS],
}

impl Scheduler {
    pub const fn new() -> Self {
        Self { slots: [TaskSlot::empty(); MAX_TASKS] }
    }

    pub fn spawn(&mut self, id: u8, priority: u8) -> bool {
        let mut i = 0;
        while i < MAX_TASKS {
            if self.slots[i].state == TaskState::Empty {
                self.slots[i] = TaskSlot { id, priority, state: TaskState::Ready, runs: 0 };
                return true;
            }
            i += 1;
        }
        false
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
