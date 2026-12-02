// utils file

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

pub type AlgoRng = ChaCha8Rng;

pub fn make_rng(seed: Option<u64>) -> (AlgoRng, u64) {
    // let seed = seed.unwrap_or_else(|| rand::rngs::SysRng::next_u64());
    let seed = seed.unwrap_or_else(|| 19);
    (AlgoRng::seed_from_u64(seed), seed)
}

/// Index of the smallest value (NaN-safe through `total_cmp`).
/// Returns `None` for an empty slice.
pub fn argmin(values: &[f64]) -> Option<usize> {
    values
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i)
}
