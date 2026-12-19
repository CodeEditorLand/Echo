//! # Scheduler::Concurrency: how many tasks a named queue may run
//!
//! ## Contract
//!
//! - `Enum { Limit(usize), Unlimited }`: the closed set of answers a named
//!   queue can carry.
//! - `MUST NOT` admit a third answer (mechanism: type).
//!
//! ## Limits
//!
//! - Declaration only: the scheduler does not read or enforce `Limit`, and
//!   `Limit(0)` is not rejected here.
//! - Carries a value, never a parsed or rendered spelling.

/// The concurrency limit recorded for one named queue.
#[derive(Debug, Clone, Copy)]
pub enum Enum {
	/// Requested cap on concurrently running tasks; the scheduler does not
	/// enforce it yet.
	Limit(usize),

	/// No concurrency cap requested; the scheduler does not enforce it yet.
	Unlimited,
}
