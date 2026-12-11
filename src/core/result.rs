use super::evaluator::EvaluationMode;
use super::problem::Objectives;
use super::stopping::StopReason;
use std::time::Duration;
///
/// Optimization result of single objective.
///
pub struct SingleResult<G> {
    pub best_genome: G,
    pub best_fitness: f64,
    pub evaluations: usize,
    pub iterations: usize,
    pub history: Vec<f64>,
    pub stop_reason: StopReason,
    pub elapsed: Duration,
    pub evaluation_mode: EvaluationMode,
    pub algo_name: String,
    pub algo_config: String,
}

///
/// Optimization result of multi-objectives.
///
pub struct ParetoResult<G> {
    pub front: Vec<(G, Objectives)>,
    pub evaluations: usize,
    pub history: Vec<f64>, // e.g. hypervolume per generation
}
