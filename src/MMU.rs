use super::{PageTable, PageTableEntry};

pub fn translate(virtual_addr: u32, page_table: &PageTable) -> Option<u32> {
    let vpn = (virtual_addr >> 12) as usize;
    let offset = virtual_addr & 0xFFF;

    let entry = page_table.entries[vpn];

    if !entry.present {
        return None;
    }

    let physical_addr = ((entry.frame as u32) << 12) | offset;

    Some(physical_addr)
}

pub fn map_page(pt: &mut PageTable, vpn: usize, frame: usize) {
    pt.entries[vpn] = PageTableEntry {
        present: true,
        frame,
    }
}
