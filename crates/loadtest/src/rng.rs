//! A small deterministic random number generator (`SplitMix64`): the same
//! seed gives every virtual user the same sequence of steps and pauses.

/// `SplitMix64` (Steele, Lea, Flood 2014).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// The generator of virtual user `vu` in a run with `seed`.
    #[must_use]
    pub fn for_user(seed: u64, vu: u64) -> Self {
        Self(seed ^ vu.wrapping_mul(0xA076_1D64_78BD_642F))
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..bound`; `bound` must not be 0.
    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    /// A factor in `[0.5, 1.5)` to spread pauses around their mean.
    pub fn jitter(&mut self) -> f64 {
        // 53 random bits make an exact f64 in [0, 1).
        #[allow(clippy::cast_precision_loss)]
        let unit = (self.next_u64() >> 11) as f64 / (1_u64 << 53) as f64;
        0.5 + unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        let mut a = Rng::for_user(7, 3);
        let mut b = Rng::for_user(7, 3);
        let first: Vec<u64> = (0..5).map(|_| a.next_u64()).collect();
        let second: Vec<u64> = (0..5).map(|_| b.next_u64()).collect();
        assert_eq!(first, second);
        assert_ne!(
            Rng::for_user(7, 4).next_u64(),
            first[0],
            "another user, another sequence"
        );
        assert_ne!(
            Rng::for_user(8, 3).next_u64(),
            first[0],
            "another seed, another sequence"
        );
    }

    #[test]
    fn splitmix_matches_the_reference_values() {
        // Reference: SplitMix64 seeded with 0 (Vigna's splitmix64.c).
        let mut rng = Rng(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn below_and_jitter_stay_in_range() {
        let mut rng = Rng::for_user(1, 1);
        let mut seen = [false; 3];
        for _ in 0..1000 {
            let n = rng.below(3);
            seen[usize::try_from(n).unwrap_or(0)] = true;
            let j = rng.jitter();
            assert!((0.5..1.5).contains(&j), "{j}");
        }
        assert_eq!(seen, [true; 3], "every value comes up");
    }
}
