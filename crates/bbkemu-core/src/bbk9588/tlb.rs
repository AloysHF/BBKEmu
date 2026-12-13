//! R4000-style TLB for the JZ4740: 32 dual entries.
//!
//! Each entry maps two adjacent virtual pages (VPN2): the even page uses
//! EntryLo0, the odd page EntryLo1. Matching compares the virtual page number
//! against `EntryHi.VPN2` with the low bits selected by PageMask ignored. The
//! low byte of EntryHi holds the ASID unless both EntryLo G bits are set.

/// Number of TLB entries.
pub const TLB_ENTRIES: usize = 32;
/// EntryHi VPN2 occupies bits 31..13.
const ENTRYHI_VPN_SHIFT: u32 = 13;

#[derive(Clone, Copy, Debug, Default)]
struct Entry {
    entry_hi: u32,
    lo0: u32,
    lo1: u32,
    page_mask: u32,
    valid: bool,
}

/// A successful TLB lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TlbHit {
    /// Translated physical page number (address = pfn << 12 | offset).
    pub pfn: u32,
    /// Caching bits from the matching EntryLo.
    pub bits: u32,
    /// Whether the entry is global.
    pub global: bool,
}

#[derive(Clone, Debug)]
pub struct Tlb {
    entries: [Entry; TLB_ENTRIES],
    random: usize,
}

impl Default for Tlb {
    fn default() -> Self {
        Self::new()
    }
}

impl Tlb {
    pub fn new() -> Self {
        Self {
            entries: [Entry::default(); TLB_ENTRIES],
            random: 0,
        }
    }

    /// Page size in bytes implied by a PageMask value (MIPS32 R4000 table).
    /// Each successive size sets two more mask bits starting at bit 13.
    pub fn page_size(page_mask: u32) -> usize {
        let ones = (page_mask & 0x07ff_e000).count_ones();
        4096usize << ones
    }

    /// Number of low VPN2 bits ignored for a PageMask, i.e. `log2(page/8K)`.
    fn vpn2_mask_shift(page_mask: u32) -> u32 {
        let page = Self::page_size(page_mask);
        if page <= 4096 {
            0
        } else {
            // page / 8192 is a power of two for every valid mask.
            (page / (8 * 1024)).trailing_zeros()
        }
    }

    /// TLBWI: write the indexed entry.
    pub fn write_indexed(
        &mut self,
        index: usize,
        entry_hi: u32,
        lo0: u32,
        lo1: u32,
        page_mask: u32,
    ) {
        if index < TLB_ENTRIES {
            self.entries[index] = Entry {
                entry_hi,
                lo0,
                lo1,
                page_mask,
                valid: true,
            };
        }
    }

    /// TLBWR: write the entry selected by CP0.Random.
    pub fn write_random(&mut self, entry_hi: u32, lo0: u32, lo1: u32, page_mask: u32) {
        let index = self.random;
        self.write_indexed(index, entry_hi, lo0, lo1, page_mask);
    }

    pub fn set_random(&mut self, random: usize) {
        self.random = random % TLB_ENTRIES;
    }

    /// TLBR: return the raw fields of an entry.
    pub fn raw(&self, index: usize) -> (u32, u32, u32, u32) {
        let e = self.entries[index.min(TLB_ENTRIES - 1)];
        (e.entry_hi, e.lo0, e.lo1, e.page_mask)
    }

    /// TLBP: find the entry matching a VPN2/ASID, returning its index or
    /// `0x8000_0000` on a miss.
    pub fn probe(&self, vpn2: u32, asid: u8) -> u32 {
        for (i, entry) in self.entries.iter().enumerate() {
            if !entry.valid {
                continue;
            }
            let global = entry.lo0 & 1 != 0 && entry.lo1 & 1 != 0;
            if !global && (entry.entry_hi & 0xff) != asid as u32 {
                continue;
            }
            let shift = Self::vpn2_mask_shift(entry.page_mask);
            let mask = !0u32 << shift;
            let entry_vpn2 = entry.entry_hi >> ENTRYHI_VPN_SHIFT;
            if (vpn2 & mask) == (entry_vpn2 & mask) {
                return i as u32;
            }
        }
        0x8000_0000
    }

    /// Probe by full virtual address.
    pub fn lookup(&self, vaddr: u32, asid: u8) -> Option<TlbHit> {
        let vpn2 = vaddr >> ENTRYHI_VPN_SHIFT;
        for entry in &self.entries {
            if !entry.valid {
                continue;
            }
            let global = entry.lo0 & 1 != 0 && entry.lo1 & 1 != 0;
            if !global && (entry.entry_hi & 0xff) != asid as u32 {
                continue;
            }
            let shift = Self::vpn2_mask_shift(entry.page_mask);
            let mask = !0u32 << shift;
            let entry_vpn2 = entry.entry_hi >> ENTRYHI_VPN_SHIFT;
            if (vpn2 & mask) != (entry_vpn2 & mask) {
                continue;
            }
            // EntryLo0/1 select the even/odd half of the VPN2 pair. The
            // selector is the address bit just above the page offset.
            let selector_bit = 12 + (page_size_to_ones(entry.page_mask));
            let lo = if (vaddr >> selector_bit) & 1 != 0 {
                entry.lo1
            } else {
                entry.lo0
            };
            if lo & 2 == 0 {
                continue;
            }
            return Some(TlbHit {
                pfn: lo >> 6,
                bits: lo & 0x3f,
                global,
            });
        }
        None
    }
}

/// Number of set mask-bit pairs in a PageMask.
fn page_size_to_ones(page_mask: u32) -> u32 {
    (page_mask & 0x07ff_e000).count_ones()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lo(pfn: u32) -> u32 {
        (pfn << 6) | 0x06
    }

    fn hi(vpn2: u32, asid: u8) -> u32 {
        (vpn2 << ENTRYHI_VPN_SHIFT) | asid as u32
    }

    #[test]
    fn page_sizes_follow_pagemask() {
        assert_eq!(Tlb::page_size(0), 4096);
        assert_eq!(Tlb::page_size(0x0000_6000), 16384);
        assert_eq!(Tlb::page_size(0x0001_e000), 65536);
    }

    #[test]
    fn indexed_write_maps_even_and_odd_pages() {
        let mut tlb = Tlb::new();
        // VPN2 = 0x2000 covers vaddrs 0x0400_0000 (even) and 0x0400_1000
        // (odd), because VPN2 = vaddr >> 13.
        tlb.write_indexed(0, hi(0x2000, 0), lo(0x1000), lo(0x1001), 0);
        let even = tlb.lookup(0x0400_0000, 0).expect("even page");
        let odd = tlb.lookup(0x0400_1000, 0).expect("odd page");
        assert_eq!(even.pfn, 0x1000);
        assert_eq!(odd.pfn, 0x1001);
    }

    #[test]
    fn asid_mismatch_misses() {
        let mut tlb = Tlb::new();
        tlb.write_indexed(1, hi(0x2800, 3), lo(0x2000), lo(0x2001), 0);
        assert!(tlb.lookup(0x0500_0000, 3).is_some());
        assert!(tlb.lookup(0x0500_0000, 4).is_none());
    }

    #[test]
    fn global_entries_ignore_asid() {
        let mut tlb = Tlb::new();
        let global_lo = lo(0x3000) | 1;
        tlb.write_indexed(2, hi(0x3000, 0), global_lo, global_lo, 0);
        assert!(tlb.lookup(0x0600_0000, 7).is_some());
    }

    #[test]
    fn an_invalid_entry_misses() {
        let mut tlb = Tlb::new();
        tlb.write_indexed(3, hi(0x3800, 0), lo(0x4000) & !2, lo(0x4001), 0);
        assert!(tlb.lookup(0x0700_0000, 0).is_none());
    }

    #[test]
    fn a_16k_page_ignores_low_vpn2_bits() {
        let mut tlb = Tlb::new();
        // 16K page: mask shift 2, so VPN2 0x2000 and 0x2001 map the same
        // entry; bit 2 of VPN2 selects even/odd EntryLo.
        tlb.write_indexed(4, hi(0x2000, 0), lo(0x1000), lo(0x1001), 0x6000);
        assert!(tlb.lookup(0x0400_0000, 0).is_some());
    }
}
