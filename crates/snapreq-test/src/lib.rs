//! SnapRequest assertions, collection runner and reporters.

pub mod assert;
pub mod bench;
pub mod capture;
pub mod data;
pub mod flow;
pub mod report;
pub mod run;
pub mod script;
pub mod session;

pub use assert::{Assertions, Outcome};
pub use capture::{Captured, Capturer};
pub use flow::{FlowRun, FlowSteps, StepRun, run_flow, run_flow_steps, run_flow_with};
pub use report::Report;
pub use run::{Iteration, Plan, RunOptions, Unit, UnitRun, execute, request_keys, resolve_unit};
pub use session::{
    Live, Progress, RequestRun, RunOutcome, SendSpec, Session, SessionState, Target,
};

/// Errors produced by `snapreq-test`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An error from the core HTTP engine.
    #[error(transparent)]
    Core(#[from] snapreq_core::Error),
}

/// Convenience alias for results in `snapreq-test`.
pub type Result<T, E = Error> = std::result::Result<T, E>;
