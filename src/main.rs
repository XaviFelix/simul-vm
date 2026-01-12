use git_simul_vm::{MMU, PageTable, PageTableEntry};

const VIRTUAL_ADDR_BITS: u32 = 16;
const OFFSET_BITS: u32 = 12;
const VPN_BITS: u32 = VIRTUAL_ADDR_BITS - OFFSET_BITS;
const NUM_VIRTUAL_PAGES: usize = 1 << VPN_BITS;
const PAGE_SIZE: u32 = 1 << OFFSET_BITS;

fn main() {
    let mut pt = PageTable {
        entries: vec![
            PageTableEntry {
                present: false,
                frame: 0,
            };
            NUM_VIRTUAL_PAGES
        ],
    };

    //NOTE: For now
    for vpn in 0..NUM_VIRTUAL_PAGES {
        MMU::map_page(&mut pt, vpn, vpn);
    }

    // NOTE: quick test
    let virtual_addr: u32 = 0x0ABC;
    let vpn = (virtual_addr >> OFFSET_BITS) as usize;
    let offset = virtual_addr & (PAGE_SIZE - 1);

    println!("Virtual Address: 0x{:04X}", virtual_addr);
    println!("VPN: {}", vpn);
    println!("Offset: {}", offset);

    match MMU::translate(virtual_addr, &pt) {
        Some(pa) => {
            println!("Mapped Frame: {}", pt.entries[vpn].frame);
            println!("Physical Address: 0x{:04X}", pa);
        }
        None => {
            println!("FAULT: invalid or unmapped address");
        }
    }
    println!("PageTable: {:?}", &pt);
}
