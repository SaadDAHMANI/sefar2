use serde::Serialize;
use std::fmt;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Error)]
#[serde(tag = "code", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Error {
    /// A configuration value is invalid (swarm_size = 0, c1 < 0, ...).
    InvalidConfig(String),
    /// The problem definition is inconsistent (empty domain, lower > upper, ...).
    InvalidProblem(String),
    /// The objective returned NaN (or another unusable value).
    NonFiniteFitness,
    /// Thread pool error,
    ThreadPool(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidConfig(m) => write!(f, "invalid configuration: {m}"),
            Error::InvalidProblem(m) => write!(f, "invalid problem: {m}"),
            Error::NonFiniteFitness => write!(f, "objective function returned NaN"),
            Error::ThreadPool(m) => write!(f, "thread pool error: {m}"),
        }
    }
}
