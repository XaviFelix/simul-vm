#[derive(Clone, Copy, Debug)]
pub struct PageTableEntry {
    pub present: bool,
    pub frame: usize,
}

#[derive(Debug)]
pub struct PageTable {
    pub entries: Vec<PageTableEntry>,
}
