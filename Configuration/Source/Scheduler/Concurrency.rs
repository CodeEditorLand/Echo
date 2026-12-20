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
//! - `Limit(0)` is rejected by `Builder::Struct::WithQueue` (and skipped in
//!   `Scheduler::Struct::Create`) rather than rejected by this enum's type.
//! - Carries a value, never a parsed or rendered spelling.

/// The concurrency limit recorded for one named queue.
#[derive(Debug, Clone, Copy)]
pub enum Enum {
	/// Requested cap on concurrently running tasks; enforced by
	/// `Scheduler::Struct::SubmitTo`.
	Limit(usize),

	/// No concurrency cap requested; `SubmitTo` runs the task ungated.
	Unlimited,
}
