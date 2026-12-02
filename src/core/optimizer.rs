use super::problem::Problem;
use crate::core::config::AlgorithmConfig;
use crate::core::error::Error;
///
/// Define the Optimizer trait.
///
pub trait Optimizer<P: Problem> {
    type Output;
    type Config: AlgorithmConfig;

    fn name(&self) -> &'static str;

    fn config(&self) -> &Self::Config;

    fn optimize(&mut self, problem: &mut P) -> Result<Self::Output, Error>;
}
