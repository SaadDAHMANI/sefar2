use serde::Serialize;
use std::fmt;

/// Coarse category, so an agent knows who has to act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Algorithm parameters are wrong: change the config and retry.
    Config,
    /// The problem definition is wrong: fix the objective or bounds.
    Problem,
    /// A failure during the run (for example a NaN objective).
    Runtime,
    /// The environment failed (threads, resources).
    Environment,
}

/// One invalid configuration value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Issue {
    pub parameter: String,
    pub received: String,
    pub expected: String,
}

impl Issue {
    pub fn new(parameter: &str, received: impl fmt::Display, expected: &str) -> Self {
        Self {
            parameter: parameter.into(),
            received: received.to_string(),
            expected: expected.into(),
        }
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` received {}, expected {}",
            self.parameter, self.received, self.expected
        )
    }
}

fn format_issues(issues: &[Issue]) -> String {
    issues
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join("; ")
}

fn dimension_suffix(dimension: &Option<usize>) -> String {
    dimension.map_or(String::new(), |d| format!(" (dimension {d})"))
}

#[derive(Debug, Clone, PartialEq, Serialize, thiserror::Error)]
#[serde(tag = "code", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Error {
    /// One or more configuration values are invalid.
    #[error("invalid configuration: {}", format_issues(issues))]
    InvalidConfig { issues: Vec<Issue> },

    /// The problem definition is inconsistent.
    #[error("invalid problem: {what}{}", dimension_suffix(dimension))]
    InvalidProblem {
        /// What is wrong, e.g. "lower bound greater than upper bound".
        what: String,
        /// Index of the offending dimension, when relevant.
        dimension: Option<usize>,
    },

    /// The objective returned NaN.
    #[error("objective returned NaN (iteration {iteration}, candidate {candidate})")]
    NonFiniteFitness {
        iteration: usize,
        candidate: usize,
        /// The genome that produced the NaN (empty if unavailable).
        genome: Vec<f64>,
    },

    /// The Rayon thread pool could not be created.
    #[error("thread pool error: {message}")]
    ThreadPool { message: String },

    #[error("i/o error on `{path}`: {message}")]
    Io { path: String, message: String },
}

impl Error {
    /// Shortcut for a single invalid parameter.
    pub fn config(parameter: &str, received: impl fmt::Display, expected: &str) -> Self {
        Error::InvalidConfig {
            issues: vec![Issue::new(parameter, received, expected)],
        }
    }

    pub fn problem(what: impl Into<String>, dimension: Option<usize>) -> Self {
        Error::InvalidProblem {
            what: what.into(),
            dimension,
        }
    }

    /// Stable machine-readable code.
    pub fn code(&self) -> &'static str {
        match self {
            Error::InvalidConfig { .. } => "invalid_config",
            Error::InvalidProblem { .. } => "invalid_problem",
            Error::NonFiniteFitness { .. } => "non_finite_fitness",
            Error::ThreadPool { .. } => "thread_pool",
            Error::Io { .. } => "io",
        }
    }

    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::InvalidConfig { .. } => ErrorKind::Config,
            Error::InvalidProblem { .. } => ErrorKind::Problem,
            Error::NonFiniteFitness { .. } => ErrorKind::Runtime,
            Error::ThreadPool { .. } => ErrorKind::Environment,
            Error::Io { .. } => ErrorKind::Environment,
        }
    }

    /// True if retrying with a changed configuration can succeed.
    pub fn is_fixable_by_config(&self) -> bool {
        matches!(self.kind(), ErrorKind::Config | ErrorKind::Environment)
    }

    /// What to try next, written for an agent.
    pub fn hint(&self) -> &'static str {
        match self {
            Error::InvalidConfig { .. } => {
                "Change the listed parameters to values matching `expected`, then call again."
            }
            Error::InvalidProblem { .. } => {
                "The problem definition must be fixed: check domain() returns finite bounds with lower <= upper and matching lengths."
            }
            Error::NonFiniteFitness { .. } => {
                "The objective returned NaN. Guard against 0/0, sqrt or ln of negatives, and inf - inf. Return a large finite value or f64::INFINITY for infeasible points instead."
            }
            Error::ThreadPool { .. } => "Reduce the thread count or use the Sequential evaluator.",
            Error::Io { .. } => {
                "Check that the path exists, is writable, and the disk is not full."
            }
        }
    }

    /// JSON object for the agent: error fields plus kind and hint.
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap_or_default();
        if let Some(o) = v.as_object_mut() {
            o.insert(
                "kind".into(),
                serde_json::to_value(self.kind()).unwrap_or_default(),
            );
            o.insert("hint".into(), self.hint().into());
            o.insert("message".into(), self.to_string().into());
        }
        v
    }
}
