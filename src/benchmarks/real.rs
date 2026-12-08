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

/// Bent Cigar Function (CEC 2017)
pub struct F1 {
    pub dim: usize,
}

impl F1 {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }
}
impl Problem for F1 {
    type Genome = Vec<f64>;
    type Fitness = f64;
    type Domain = Bounds;

    fn domain(&self) -> Bounds {
        Bounds::uniform(-100.0, 100.0, self.dim)
    }

    fn evaluate(&mut self, genome: &Self::Genome) -> Self::Fitness {
        genome[0].powi(2) + 1e6 * genome.iter().skip(1).map(|v| v * v).sum::<f64>() + 100.0
    }
}
