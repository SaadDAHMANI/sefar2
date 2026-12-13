use crate::core::problem::Bounds;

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
    pub info: RunInfo,
    pub bounds: Option<Bounds>,
}

///
/// Optimization result of multi-objectives.
///
pub struct ParetoResult<G> {
    pub front: Vec<(G, Objectives)>,
    pub evaluations: usize,
    pub history: Vec<f64>, // e.g. hypervolume per generation
}

/// Store run info.
#[derive(Debug, Clone, PartialEq)]
pub struct RunInfo {
    pub algorithm: String,
    pub parameters: serde_json::Value,
    pub evaluator: EvaluationMode,
    pub dimension: usize,
    pub seed: u64,
}
