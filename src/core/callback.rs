///
/// Controle optimization progression.
///
use std::ops::ControlFlow;

/// Store optimization progression.
///
pub struct Progress<'a, G: ?Sized> {
    pub iteration: usize,
    pub evaluations: usize,
    pub best_genome: &'a G,
    pub best_fitness: f64,
}
impl<'a, G: ?Sized> Progress<'a, G> {
    pub fn new(
        iteration: usize,
        evaluations: usize,
        best_genome: &'a G,
        best_fitness: f64,
    ) -> Self {
        Self {
            iteration,
            evaluations,
            best_genome,
            best_fitness,
        }
    }
}

pub type Callback<'a> = Box<dyn FnMut(&Progress<'_, [f64]>) -> ControlFlow<()> + Send + 'a>;
// pub type Callback<'a, G: ?Sized> = Box<dyn FnMut(&Progress<'_, &G>) -> ControlFlow<()> + Send + 'a>;
