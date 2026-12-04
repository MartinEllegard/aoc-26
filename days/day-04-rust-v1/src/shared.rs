const WILDCARD_INSTRUCTION: u8 = b'?';

/// Check if candidate p fits in barcode
/// `slots` is scratch space of at least `p` entries, reset here before use
fn fits(barcode: &[u8], p: usize, slots: &mut [Option<u8>]) -> bool {
    let slots = &mut slots[..p];
    slots.fill(None);

    for (i, &colour) in barcode.iter().enumerate() {
        if colour == WILDCARD_INSTRUCTION {
            continue;
        }
        match slots[i % p] {
            None => {
                /* claim the checked slot */
                slots[i % p] = Some(colour);
            }
            Some(seen) if seen != colour => {
                /* conflict: p creates conflict */
                return false;
            }
            Some(_) => { /* same colour: continue loop */ }
        }
    }
    // survived the whole barcode
    true
}

/// Find the minimum instructions need to create barcode
/// returns p <- minimum instructions
pub(crate) fn find_minimum_instructions(barcode: &[u8]) -> usize {
    // Could list of instruction p = 1,2,3,4 produce barcode
    // Fixed p: i % p
    // `?rv` with p = 1: r and v land in the same group, so it fails. With p = 2: the groups are {?, v} and {r}, so the answer is 2
    // `o??v???y` with p = 4: positions 3 and 7 share a group but hold v and y, so it fails. With p = 5: o, v and y all land in different groups, so the answer is 5
    if barcode.is_empty() {
        return 0;
    }

    let mut slots = vec![None; barcode.len()];
    for p in 1..=barcode.len() {
        if fits(barcode, p, &mut slots) {
            return p;
        }
    }
    unreachable!("p == len always fits")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_rejects_conflicting_period() {
        let mut slots = vec![None; 3];
        assert!(!fits(b"?rv", 1, &mut slots));
    }

    #[test]
    fn fits_accepts_valid_period_with_dirty_buffer() {
        let mut slots = vec![Some(b'x'); 3];
        assert!(fits(b"?rv", 2, &mut slots));
    }

    #[test]
    fn fits_long_barcode() {
        let mut slots = vec![None; 8];
        assert!(!fits(b"o??v???y", 4, &mut slots));
        assert!(fits(b"o??v???y", 5, &mut slots));
    }

    #[test]
    fn empty_input_needs_zero_instructions() {
        assert_eq!(find_minimum_instructions(b""), 0);
    }

    #[test]
    fn all_wildcards_need_one_instruction() {
        assert_eq!(find_minimum_instructions(b"???"), 1);
    }

    #[test]
    fn no_repetition_needs_full_length() {
        assert_eq!(find_minimum_instructions(b"rgb"), 3);
    }

    #[test]
    fn repeating_pattern_needs_pattern_length() {
        assert_eq!(find_minimum_instructions(b"rgbrgbrgbr"), 3);
    }

    #[test]
    fn wildcard_prefix_needs_two_instructions() {
        assert_eq!(find_minimum_instructions(b"?rv"), 2);
    }

    #[test]
    fn sparse_wildcards_need_five_instructions() {
        assert_eq!(find_minimum_instructions(b"o??v???y"), 5);
    }
}
