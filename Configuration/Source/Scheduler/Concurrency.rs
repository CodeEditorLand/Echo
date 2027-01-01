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
//! - `Limit(0)` is rejected by `Builder::SchedulerBuilder::WithQueue` (and skipped in
//!   `Scheduler::EchoScheduler::Create`) rather than rejected by this enum's type; the
//!   refusal is pinned by
//!   `Test::a_zero_queue_limit_is_refused_and_the_task_still_runs`.
//! - Limits are per named queue: two queues each carry their own cap, pinned by
//!   `Test::named_queue_limits_are_independent`.
//! - Carries a value, never a parsed or rendered spelling.

/// The concurrency limit recorded for one named queue.
#[derive(Debug, Clone, Copy)]
pub enum SchedulerConcurrency {

	/// Requested cap on concurrently running tasks; enforced by
	/// `Scheduler::EchoScheduler::SubmitTo`.
	Limit(usize),

	/// No concurrency cap requested; `SubmitTo` runs the task ungated.
	Unlimited,
}
