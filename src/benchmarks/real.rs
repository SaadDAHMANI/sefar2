use crate::core::problem::{Bounds, Problem};

/// Sphere problem benchmark.
///
#[derive(Clone)]
pub struct Sphere {
    pub dim: usize,
}

impl Sphere {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }
}

impl Problem for Sphere {
    type Genome = Vec<f64>;
    type Fitness = f64;
    type Domain = Bounds;

    fn domain(&self) -> Bounds {
        Bounds::uniform(-100.0, 100.0, self.dim)
    }

    fn evaluate(&mut self, x: &Vec<f64>) -> f64 {
        x.iter().map(|v| v * v).sum()
    }
}

/// Sum |x| benchmark function.
/// for genome = {x1, x2, ... xn}, the objective function is: Minimize (|x1| + |x2| + ... |xn|).
#[derive(Debug, Clone, Copy)]
pub struct SumAbsFunction {
    pub dim: usize,
}

impl SumAbsFunction {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }
}
impl Problem for SumAbsFunction {
    type Genome = Vec<f64>;
    type Fitness = f64;
    type Domain = Bounds;

    fn domain(&self) -> Bounds {
        Bounds::uniform(-100.0, 100.0, self.dim)
    }

    fn evaluate(&mut self, genome: &Self::Genome) -> Self::Fitness {
        genome.iter().map(|x| x.abs()).sum()
    }
}
