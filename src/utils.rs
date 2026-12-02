// utils file

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use rand::{
    Rng, RngExt,
    distr::{Distribution, Uniform},
};

pub type AlgoRng = ChaCha8Rng;

pub fn make_rng(seed: Option<u64>) -> (AlgoRng, u64) {
    // let seed = seed.unwrap_or_else(|| rand::rngs::SysRng::next_u64());
    let seed = seed.unwrap_or_else(|| 19);
    (AlgoRng::seed_from_u64(seed), seed)
}

/// `count` random indices in [0, n], with repetition.
pub fn random_indices<R: Rng + ?Sized>(count: usize, n: usize, rng: &mut R) -> Vec<usize> {
    let between = Uniform::try_from(0..n).unwrap();
    let mut rand_vec: Vec<usize> = Vec::with_capacity(count);
    for _i in 0..count {
        rand_vec.push(between.sample(rng));
    }
    rand_vec
}

/// Three distinct indices in [0, n), all different from `exclude`.
/// Requires n >= 4.
pub fn three_distinct<R: Rng + ?Sized>(n: usize, exclude: usize, rng: &mut R) -> [usize; 3] {
    let mut out = [0usize; 3];
    let mut k = 0;
    while k < 3 {
        let c = rng.random_range(0..n);
        if c != exclude && !out[..k].contains(&c) {
            out[k] = c;
            k += 1;
        }
    }
    out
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

pub fn min_with_index(values: &[f64]) -> Option<(usize, f64)> {
    let mut it = values.iter().copied().enumerate();
    let mut best = it.next()?;
    for (i, v) in it {
        if v < best.1 {
            best = (i, v);
        }
    }
    Some(best)
}
