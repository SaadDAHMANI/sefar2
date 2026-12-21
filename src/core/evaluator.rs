use crate::core::error::Issue;

use super::error::Error;
use super::problem::Problem;
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::fmt::Display;
use std::sync::{Mutex, OnceLock};

// ------------------------------------------------------------------------------------------
/// Evaluate Genomes using objective function.
///
pub trait Evaluator<P: Problem> {
    fn evaluate(&self, problem: &mut P, pop: &mut [P::Genome]) -> Vec<P::Fitness>;

    /// Evaluate one genome.
    fn evaluate_one(&self, problem: &mut P, genome: &mut P::Genome) -> P::Fitness {
        problem.evaluate(genome)
    }

    fn mode(&self) -> EvaluationMode;
}

///
/// Sequential objective function evaluation.
///
#[derive(Debug, Clone, Copy, Default)]
pub struct Sequential;

impl<P: Problem> Evaluator<P> for Sequential {
    fn evaluate(&self, problem: &mut P, pop: &mut [P::Genome]) -> Vec<P::Fitness> {
        // No clone: the problem is mutated in place.
        pop.iter_mut()
            .map(|mut g| problem.evaluate(&mut g))
            .collect()
    }

    fn mode(&self) -> EvaluationMode {
        EvaluationMode::Sequential
    }
}

// ------------------------------------------------------------------------------------------
// Parallel evaluator with one problem copy per worker thread.
///
/// The copies are cloned from the first problem passed to `evaluate` and
/// reused on every later call, so use one `Parallel` per problem.
pub struct Parallel<P> {
    pool: ThreadPool,
    copies: OnceLock<Vec<Mutex<P>>>,
}

impl<P> Parallel<P> {
    pub fn new(threads: usize) -> Result<Self, Error> {
        if threads == 0 {
            return Err(Error::InvalidConfig {
                issues: vec![Issue::new("threads", threads, "an integer >= 1")],
            });
        }
        /*
                let num_threads = threads.max(1).min(
                    std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(1),
                );
        */
        let pool = ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map_err(|e| Error::ThreadPool {
                message: e.to_string(),
            })?;

        Ok(Self {
            pool,
            copies: OnceLock::new(),
        })
    }

    pub fn with_all_cores() -> Result<Self, Error> {
        Self::new(std::thread::available_parallelism().map_or(1, |n| n.get()))
    }

    pub fn threads(&self) -> usize {
        self.pool.current_num_threads()
    }

    /// Drops the problem copies. The next `evaluate` call clones them again
    /// from the problem it receives, and the pool can be reused.
    pub fn reset(&mut self) {
        self.copies.take();
    }
}

impl<P> Evaluator<P> for Parallel<P>
where
    P: Problem + Clone + Send,
    P::Genome: Send,
    P::Fitness: Send,
{
    /// Evaluates the batch in parallel, with one problem copy per worker thread.
    /// The copies are cloned from `problem` on the first call and reused on every
    /// later call (call `reset` to clone again). A worker only uses the copy at its
    /// own thread index, so the result never depends on which thread evaluates a
    /// candidate, provided `evaluate` does not depend on state left by earlier calls.
    fn evaluate(&self, problem: &mut P, pop: &mut [P::Genome]) -> Vec<P::Fitness> {
        let copies = self.copies.get_or_init(|| {
            (0..self.threads())
                .map(|_| Mutex::new(problem.clone()))
                .collect()
        });

        self.pool.install(|| {
            // pop.par_iter()
            pop.par_iter_mut()
                .map(|g| {
                    let i = rayon::current_thread_index().expect("not in pool");
                    // A panic in an earlier objective call poisons the lock;
                    // recover the copy instead of panicking again.
                    let mut copy = copies[i].lock().unwrap_or_else(|e| e.into_inner());
                    copy.evaluate(g)
                })
                .collect()
        })
    }
    fn mode(&self) -> EvaluationMode {
        EvaluationMode::Parallel(self.threads())
    }
}
// ------------------------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EvaluationMode {
    Sequential,
    Parallel(usize),
}

impl Display for EvaluationMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sequential => write!(f, "Sequential"),
            Self::Parallel(threads) => write!(f, "Parallel ({} threads)", threads),
        }
    }
}
