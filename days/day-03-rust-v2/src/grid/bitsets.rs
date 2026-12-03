pub const WORD_BITS: usize = 64;

// Every tree evaluates this many words unconditionally, so grids up to
// 128 cells per side need no data-dependent branch.
pub const FIXED_WINDOW_WORDS: usize = 2;

#[derive(Clone, Copy)]
pub struct BitPos {
    pub word: usize,
    pub shift: usize,
}

impl BitPos {
    pub fn of(bit: usize) -> Self {
        Self {
            word: bit / WORD_BITS,
            shift: bit % WORD_BITS,
        }
    }
}

// Equally sized bitsets stored back to back; `set` is the index of one of them.
pub struct BitSets {
    words: Vec<u64>,
    words_per_set: usize,
}

impl BitSets {
    // `longest_side` bounds every bit position: a set bit is always smaller.
    pub fn new(set_count: usize, longest_side: usize) -> Self {
        let words_per_set =
            longest_side / WORD_BITS + longest_side.div_ceil(WORD_BITS).max(FIXED_WINDOW_WORDS) + 1;
        Self {
            words: vec![0; set_count * words_per_set],
            words_per_set,
        }
    }

    pub fn set_words_mut(&mut self, set: usize) -> &mut [u64] {
        &mut self.words[set * self.words_per_set..][..self.words_per_set]
    }

    pub fn set_words(&self, set: usize) -> &[u64] {
        &self.words[set * self.words_per_set..][..self.words_per_set]
    }

    pub fn insert(&mut self, set: usize, bit: usize) {
        let pos = BitPos::of(bit);
        self.set_words_mut(set)[pos.word] |= 1 << pos.shift;
    }

    pub fn three_words(&self, set: usize, first_word: usize) -> [u64; 3] {
        let words = &self.set_words(set)[first_word..first_word + 3];
        [words[0], words[1], words[2]]
    }

    // The 64 bits of `set` starting at `start_bit`; bits past the end read as zero.
    #[inline(always)]
    pub fn window(&self, set: usize, start_bit: usize) -> u64 {
        let pos = BitPos::of(start_bit);
        let (low, high) = self.word_pair(set * self.words_per_set + pos.word);
        shift_down(low, high, pos.shift)
    }

    #[inline(always)]
    fn word_pair(&self, index: usize) -> (u64, u64) {
        debug_assert!(index + 1 < self.words.len());
        // SAFETY: `index` is `set * words_per_set + word` with `set` a valid set
        // index, and `word + 1 < words_per_set` for every window the counters
        // request, so both loads stay inside `self.words`. Why: with L the
        // `longest_side` given to `new` and n = ceil(L / 64), bits are < L and
        // every requested start bit is at most L + 64 * (n - 1) (each multi-word
        // loop steps by 64 for fewer than n steps). So `word <= L / 64 + n - 1`,
        // hence `word + 1 <= L / 64 + n < words_per_set = L / 64 + max(n, 2) + 1`.
        unsafe {
            (
                *self.words.get_unchecked(index),
                *self.words.get_unchecked(index + 1),
            )
        }
    }
}

// Bits `shift..shift + 64` of the 128-bit value `high:low`, for `shift < 64`.
#[inline(always)]
pub fn shift_down(low: u64, high: u64, shift: usize) -> u64 {
    // Shifting `high` in two steps keeps shift == 0 from overflowing.
    (low >> shift) | ((high << 1) << (WORD_BITS - 1 - shift))
}

#[inline(always)]
pub fn two_windows(words: [u64; 3], shift: usize) -> [u64; 2] {
    [
        shift_down(words[0], words[1], shift),
        shift_down(words[1], words[2], shift),
    ]
}

pub fn positions_of_set_bits(words: &[u64]) -> impl Iterator<Item = usize> + '_ {
    SetBits {
        words,
        word_index: 0,
        remaining: words.first().copied().unwrap_or(0),
    }
}

struct SetBits<'a> {
    words: &'a [u64],
    word_index: usize,
    remaining: u64,
}

impl Iterator for SetBits<'_> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        while self.remaining == 0 {
            self.word_index += 1;
            self.remaining = *self.words.get(self.word_index)?;
        }
        let bit = self.remaining.trailing_zeros() as usize;
        self.remaining &= self.remaining - 1;
        Some(self.word_index * WORD_BITS + bit)
    }
}
