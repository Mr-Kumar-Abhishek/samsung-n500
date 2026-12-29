/// Samsung N500 static memory budget: 1 MB NOR flash, 128 KB SRAM.
pub const FLASH_LIMIT: usize = 1_048_576;
pub const SRAM_LIMIT: usize = 131_072;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudget {
    pub flash_limit: usize,
    pub sram_limit: usize,
    pub kernel_sram_bytes: usize,
}

impl MemoryBudget {
    pub const fn new(kernel_sram_bytes: usize) -> Self {
        Self { flash_limit: FLASH_LIMIT, sram_limit: SRAM_LIMIT, kernel_sram_bytes }
    }

    pub const fn within_sram_budget(&self) -> bool {
        self.kernel_sram_bytes <= self.sram_limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::n500fs::N500Fs;

    #[test]
    fn n500fs_fits_within_128k_sram() {
        let sz = core::mem::size_of::<N500Fs>();
        let budget = MemoryBudget::new(sz);
        assert!(budget.within_sram_budget(), "N500Fs size {sz} exceeds 128 KB SRAM");
    }
}
