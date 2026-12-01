/// Exclusive upper bound for IDs (IDs are at most 3 digits).
pub const MAX_ID: usize = 1000;

/// Bytes per fast-path record: three digits plus a newline.
const RECORD_LEN: usize = 4;
/// `b'0' * 111`: removes the ASCII offset from `d0*100 + d1*10 + d2`.
const ASCII_OFFSET: usize = b'0' as usize * 111;
/// Low bits of a packed key hold the ID (MAX_ID < 2^10).
const ID_BITS: u32 = 10;
const ID_MASK: u32 = (1 << ID_BITS) - 1;

/// Counts occurrences of each ID. Fast path for uniform 3-digit lines,
/// generic fallback for anything else.
pub fn histogram(input: &str) -> [u16; MAX_ID] {
    let bytes = input.as_bytes();
    if bytes.len() >= RECORD_LEN && bytes[RECORD_LEN - 1] == b'\n' {
        if let Some(counts) = histogram_fixed_width(bytes) {
            return counts;
        }
    }
    histogram_generic(bytes)
}

/// Returns `None` if the input is not made of 4-byte `ddd\n` records.
fn histogram_fixed_width(bytes: &[u8]) -> Option<[u16; MAX_ID]> {
    let mut counts = [0u16; MAX_ID];
    let mut bad = 0u8;
    let (records, remainder) = bytes.as_chunks::<RECORD_LEN>();
    for record in records {
        let id = (record[0] as usize * 100 + record[1] as usize * 10 + record[2] as usize)
            .wrapping_sub(ASCII_OFFSET);
        match counts.get_mut(id) {
            Some(count) => *count += 1,
            None => bad |= 1,
        }
        bad |= record[3] ^ b'\n';
    }
    (bad == 0 && remainder.is_empty()).then_some(counts)
}

/// Any digit count per line; tolerates a missing trailing newline.
fn histogram_generic(bytes: &[u8]) -> [u16; MAX_ID] {
    let mut counts = [0u16; MAX_ID];
    let mut value = 0usize;
    let mut pending = false;
    for &byte in bytes {
        if byte == b'\n' {
            // Blank lines carry no ID.
            counts[value] += pending as u16;
            value = 0;
            pending = false;
        } else {
            assert!(byte.is_ascii_digit(), "non-digit byte {byte:#04x} in input");
            value = value * 10 + (byte - b'0') as usize;
            assert!(
                value < MAX_ID,
                "ID {value} out of range (max {})",
                MAX_ID - 1
            );
            pending = true;
        }
    }
    if pending {
        counts[value] += 1;
    }
    counts
}

pub fn top3_product(counts: &[u16; MAX_ID]) -> u32 {
    let (mut first, mut second, mut third) = (0u32, 0u32, 0u32);
    for (id, &n) in counts.iter().enumerate() {
        let key = (n as u32) << ID_BITS | id as u32;
        if key > third {
            if key > first {
                third = second;
                second = first;
                first = key;
            } else if key > second {
                third = second;
                second = key;
            } else {
                third = key;
            }
        }
    }
    (first & ID_MASK) * (second & ID_MASK) * (third & ID_MASK)
}

pub fn bottom3_product(counts: &[u16; MAX_ID]) -> u32 {
    let (mut first, mut second, mut third) = (u32::MAX, u32::MAX, u32::MAX);
    for (id, &n) in counts.iter().enumerate() {
        // Unseen IDs (n == 0) wrap to the largest key, so they never win.
        let key = (n.wrapping_sub(1) as u32) << ID_BITS | id as u32;
        if key < third {
            if key < first {
                third = second;
                second = first;
                first = key;
            } else if key < second {
                third = second;
                second = key;
            } else {
                third = key;
            }
        }
    }
    (first & ID_MASK) * (second & ID_MASK) * (third & ID_MASK)
}
