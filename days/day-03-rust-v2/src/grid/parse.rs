use super::bitsets::{BitSets, WORD_BITS};
use super::Grid;

const NEWLINE: u8 = b'\n';
const BYTES_PER_PACK: usize = 8;
const LOW_BIT_OF_EACH_BYTE: u64 = 0x0101_0101_0101_0101;
// Multiplying moves the low bit of byte i to bit 56 + i (no two collide).
const GATHER_LOW_BITS: u64 = 0x0102_0408_1020_4080;
const TOP_BYTE_SHIFT: u32 = 56;

impl Grid {
    // Equal-width lines of `.` and `#`; the final newline is optional.
    pub fn parse(input: &str) -> Self {
        let bytes = input.as_bytes();
        let width = bytes
            .iter()
            .position(|&byte| byte == NEWLINE)
            .unwrap_or(bytes.len());
        assert!(width > 0, "empty grid");
        let line_len = width + 1;
        let height = (bytes.len() + 1) / line_len;
        let fits_whole_lines =
            bytes.len() + 1 == height * line_len || bytes.len() == height * line_len;
        assert!(fits_whole_lines, "grid is not rectangular");

        let mut rows = BitSets::new(height, width.max(height));
        for row in 0..height {
            let line_start = row * line_len;
            let line = &bytes[line_start..line_start + width];
            let ends_line = bytes
                .get(line_start + width)
                .is_none_or(|&byte| byte == NEWLINE);
            assert!(ends_line, "grid is not rectangular");
            pack_line(line, rows.set_words_mut(row));
        }
        Grid::from_rows(rows, width, height)
    }
}

fn pack_line(line: &[u8], words: &mut [u64]) {
    for (word, cells) in words.iter_mut().zip(line.chunks(WORD_BITS)) {
        *word = pack_cells(cells);
    }
}

fn pack_cells(cells: &[u8]) -> u64 {
    let (packs, rest) = cells.as_chunks::<BYTES_PER_PACK>();
    let mut bits = 0u64;
    for (index, pack) in packs.iter().enumerate() {
        bits |= pack_eight_cells(*pack) << (index * BYTES_PER_PACK);
    }
    let packed_cells = packs.len() * BYTES_PER_PACK;
    for (index, &cell) in rest.iter().enumerate() {
        bits |= tree_bit(cell) << (packed_cells + index);
    }
    bits
}

// '#' is 0x23 and '.' is 0x2E, so bit 0 alone tells a tree from open ground.
fn tree_bit(cell: u8) -> u64 {
    u64::from(cell & 1)
}

#[inline(always)]
fn pack_eight_cells(cells: [u8; BYTES_PER_PACK]) -> u64 {
    let tree_bits = u64::from_le_bytes(cells) & LOW_BIT_OF_EACH_BYTE;
    tree_bits.wrapping_mul(GATHER_LOW_BITS) >> TOP_BYTE_SHIFT
}
