//! # Scheduler::Methods: the pool's inherent methods
//!
//! ## Contract
//!
//! - Declares `Create`, `Stop`, `Submit` and `SubmitTo`, each a single-method
//!   `impl Scheduler::EchoScheduler` block.
//! - `MUST` keep the methods inherent on `Scheduler::EchoScheduler`; the module
//!   path is only their home, callers spell
//!   `Scheduler::EchoScheduler::<Method>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each method.

pub mod Create;

pub mod Stop;

pub mod Submit;

pub mod SubmitTo;
