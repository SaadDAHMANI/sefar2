use rand::{Rng, RngExt};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryHandling {
    Clamp,
    Reflect,
    RandomReinit,
    AlgoCustom,
}

impl BoundaryHandling {
    /// Returns true if `x` was outside [lo, hi] and has been repaired.
    pub fn apply<R: Rng + ?Sized>(&self, x: &mut f64, lo: f64, hi: f64, rng: &mut R) -> bool {
        if *x >= lo && *x <= hi {
            return false;
        }
        match self {
            BoundaryHandling::Clamp => {
                *x = x.clamp(lo, hi);
            }
            BoundaryHandling::Reflect => {
                let w = hi - lo;
                if w == 0.0 {
                    *x = lo;
                } else {
                    // Triangle-wave fold: period 2w, then mirror the second half.
                    let t = (*x - lo).rem_euclid(2.0 * w);
                    *x = if t <= w { lo + t } else { lo + 2.0 * w - t };
                }
            }
            BoundaryHandling::RandomReinit => {
                *x = if hi > lo {
                    rng.random_range(lo..=hi)
                } else {
                    lo
                };
            }
            BoundaryHandling::AlgoCustom => (),
        }
        true
    }
}

#[cfg(test)]
mod boundary_handling_tests {
    use super::*;

    #[test]
    fn apply_when_bellow_lb_test() {
        let bh = BoundaryHandling::Clamp;
        let mut x = -10.00f64;
        let mut rng = rand::rng();

        bh.apply(&mut x, 0.0, 100.0, &mut rng);
        assert_eq!(x, 0.0);
    }
}
