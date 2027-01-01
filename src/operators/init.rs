// init file

use crate::core::problem::Bounds;
use rand::{
    Rng, RngExt,
    distr::{Distribution, Uniform},
};

// pub fn real_uniform(n: usize, bounds: &Bounds, rng: &mut impl Rng) -> Vec<Vec<f64>> {
pub fn real_uniform<R: Rng + ?Sized>(n: usize, b: &Bounds, rng: &mut R) -> Vec<Vec<f64>> {
    (0..n)
        .map(|_| {
            b.lower
                .iter()
                .zip(&b.upper)
                .map(|(&l, &u)| rng.random_range(l..=u))
                .collect()
        })
        .collect()
}

pub fn real_uniform_one(bounds: &Bounds, rng: &mut impl Rng) -> Vec<f64> {
    bounds
        .lower
        .iter()
        .zip(&bounds.upper)
        .map(|(&a, &b)| rng.random_range(a..=b))
        .collect()
}

pub fn binary_uniform(n: usize, length: usize, rng: &mut impl Rng) -> Vec<Vec<bool>> {
    (0..n)
        .map(|_| (0..length).map(|_| rng.random_bool(0.5)).collect())
        .collect()
}

pub fn binary_uniform_as_u8(n: usize, length: usize, rng: &mut impl Rng) -> Vec<Vec<u8>> {
    (0..n)
        .map(|_| {
            (0..length)
                .map(|_| u8::from(rng.random_bool(0.5)))
                .collect()
        })
        .collect()
}

pub fn fill_by_random_uniform(buf: &mut [f64], rng: &mut impl Rng, lb: f64, ub: f64) {
    if let Ok(between) = Uniform::try_from(lb..=ub) {
        for x in buf.iter_mut() {
            *x = between.sample(rng);
        }
    }
}
