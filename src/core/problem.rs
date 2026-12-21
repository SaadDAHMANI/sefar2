// Define the Problem trait.

///
/// This trait define optimization problem.
///
pub trait Problem {
    /// *Genome*: represents a candidate solution of optimization problem.
    ///
    type Genome: Clone;

    /// *Fitness*: respresent the output of the objective function (here, *fn evaluate(&mut self, x: &Vec<f64>) -> f64² {...}*).
    type Fitness;

    /// Description of the search space: `Bounds` for real problems,
    /// a length for binary ones, and so on.
    type Domain;

    /// Return the objective function evaluation for a candidate solution 'Genome'.
    ///  
    /// *Constraints handling:*
    ///
    /// Use a graded penalty, not a constant.
    /// Returning a flat f64::INFINITY or a constant value (ex., 1e15) for every infeasible point gives the swarm no direction.
    /// If the whole initial swarm is infeasible, all fitness values are equal and the optimizationn algorithm stalls.
    /// Adding the violation (cost + weight * violation, or BIG_number + violation) lets the swarm move toward feasibility.
    ///
    /// *Example:*
    /// In the following example:
    /// Genome : Vec<f64>,
    /// Fitness : f64,
    ///
    /// ```ignore
    /// fn evaluate(&mut self, x: &Vec<f64>) -> f64 {
    ///
    ///    let cost = x[0] * x[0] + x[1] * x[1];
    /// // constraint: x0 + x1 >= 1  ->  g = 1 - x0 - x1 <= 0
    ///    let violation = (1.0 - x[0] - x[1]).max(0.0);
    ///    if violation > 0.0 {
    ///      cost + 1e6 * violation       // Apply graded penalty. Return cost + weight * violation.
    ///  } else {
    ///      cost
    ///  }
    /// }
    /// ```
    fn evaluate(&mut self, genome: &mut Self::Genome) -> Self::Fitness;
    fn domain(&self) -> Self::Domain;
}

/// Define the trait for Continuous Problems.
///
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a single-objective real problem",
    note = "requires Genome = Vec<f64>, Fitness = f64, Domain = Bounds"
)]
pub trait SingleObjectiveReal: Problem<Genome = Vec<f64>, Fitness = f64, Domain = Bounds> {}

impl<T> SingleObjectiveReal for T where T: Problem<Genome = Vec<f64>, Fitness = f64, Domain = Bounds>
{}

/// Define the trait for Binary Problems.
///
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a single-objective binary problem",
    note = "requires Genome = Vec<bool>, Fitness = f64, Domain = usize"
)]
pub trait SingleObjectiveBinary:
    Problem<Genome = Vec<bool>, Fitness = f64, Domain = usize>
{
}
impl<T> SingleObjectiveBinary for T where
    T: Problem<Genome = Vec<bool>, Fitness = f64, Domain = usize>
{
}

/// Lower bound, Upper bound and Dimensions for real problems.
///
#[derive(Debug, Clone, serde::Serialize)]
pub struct Bounds {
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
}

impl Bounds {
    pub fn uniform(lower: f64, upper: f64, dim: usize) -> Self {
        Bounds {
            lower: vec![lower; dim],
            upper: vec![upper; dim],
        }
    }
    pub fn dimension(&self) -> usize {
        self.lower.len()
    }
}

/// Fitness for multi-objective problems
pub type Objectives = Vec<f64>;
