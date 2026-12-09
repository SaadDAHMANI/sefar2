pub mod algorithms;
pub mod benchmarks;
pub mod core;
pub mod operators;
pub mod utils;

pub mod prelude {

    pub use crate::algorithms::eao::{Eao, EaoConfig};
    pub use crate::algorithms::gsk::{Gsk, GskConfig};
    pub use crate::algorithms::pso::{Pso, PsoConfig};
    //----------------------------------------------------
    pub use crate::core::callback::{Callback, Progress};
    pub use crate::core::config::AlgorithmConfig;
    pub use crate::core::error::{Error, Issue};
    pub use crate::core::evaluator::{EvaluationMode, Evaluator, Parallel, Sequential};
    pub use crate::core::optimizer::Optimizer;
    pub use crate::core::problem::{Bounds, Problem, SingleObjectiveBinary, SingleObjectiveReal};
    pub use crate::core::result::SingleResult;
    pub use crate::core::stopping::{StopReason, Stopping};
    pub use crate::operators::boundary::BoundaryHandling;
    //----------------------------------------------------
}
