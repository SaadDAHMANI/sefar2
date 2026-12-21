use crate::core::problem::{Bounds, Problem};

/// Sum of Different Power Function (CEC 2017)
pub struct F2 {
    pub dim: usize,
}

impl F2 {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }
}
impl Problem for F2 {
    type Genome = Vec<f64>;
    type Fitness = f64;
    type Domain = Bounds;

    fn domain(&self) -> Bounds {
        Bounds::uniform(-100.0, 100.0, self.dim)
    }

    fn evaluate(&mut self, genome: &mut Self::Genome) -> Self::Fitness {
        genome
            .iter()
            .enumerate()
            .map(|(i, v)| v.abs().powi(i as i32 + 1))
            .sum::<f64>()
            + 200.0
    }
}
