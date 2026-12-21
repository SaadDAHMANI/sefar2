// CEC 2011

use crate::core::problem::{Bounds, Problem};

/// F1 (CEC 2011)
/// x* = [1, 5, -1.5, 4.8, 2, 4.9], with f(x*) = 0
#[derive(Debug, Default, Clone, Copy)]
pub struct Cec11F1 {}

impl Cec11F1 {
    pub fn new() -> Self {
        Self {}
    }
}

impl Problem for Cec11F1 {
    type Genome = Vec<f64>;
    type Fitness = f64;
    type Domain = Bounds;

    fn domain(&self) -> Bounds {
        Bounds::uniform(-6.4, 6.35, 6)
    }

    fn evaluate(&mut self, genome: &mut Self::Genome) -> Self::Fitness {
        let theta = 2.0 * std::f64::consts::PI / 100.0;
        let (a1, w1, a2, w2, a3, w3) = (
            genome[0], genome[1], genome[2], genome[3], genome[4], genome[5],
        );

        (0..=100)
            .map(|t| {
                let tt = t as f64 * theta;
                let y = a1 * (w1 * tt + a2 * (w2 * tt + a3 * (w3 * tt).sin()).sin()).sin();
                let y0 = (5.0 * tt - 1.5 * (4.8 * tt + 2.0 * (4.9 * tt).sin()).sin()).sin();
                (y - y0).powi(2)
            })
            .sum::<f64>()
    }
}
