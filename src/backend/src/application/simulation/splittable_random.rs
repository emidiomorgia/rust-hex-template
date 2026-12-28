/// Stesso generatore di `java.util.SplittableRandom` (SplitMix64): a parita' di seed produce la stessa
/// sequenza, quindi gli stessi risultati della versione Java.
pub struct SplittableRandom {
    seed: u64,
}

impl SplittableRandom {
    const GOLDEN_GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

    pub fn new(seed: i64) -> Self {
        Self {
            seed: seed.cast_unsigned(),
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.seed = self.seed.wrapping_add(Self::GOLDEN_GAMMA);
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Valore uniforme in [0, 1), con 53 bit di precisione.
    pub fn next_f64(&mut self) -> f64 {
        const UNIT: f64 = 1.0 / (1_u64 << 53) as f64;
        (self.next_u64() >> 11) as f64 * UNIT
    }
}

/// `String.hashCode()` di Java, sulle unita' UTF-16.
pub fn java_hash_code(value: &str) -> i32 {
    value.encode_utf16().fold(0_i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    })
}
