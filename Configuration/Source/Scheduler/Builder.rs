//! # Scheduler::Builder: how a pool is configured
//!
//! ## Contract
//!
//! - `Create::Fn() -> Self` and `Default::Fn() -> Self`: a builder whose count
//!   is `num_cpus::get().max(2)`.
//! - `WithWorkerCount::Fn(Count: usize) -> Self`: sets the worker count; a
//!   count of `0` is replaced by the logical CPU count, at least two.
//! - `WithQueue::Fn(Name: &str, Limit: Concurrency::SchedulerConcurrency) ->
//!   Self`: records a named-queue limit; a zero `Limit` is refused and not
//!   recorded.
//! - `Build::Fn(self) -> super::Struct`: emits the `land:echo:scheduler:start`
//!   telemetry event and starts the pool.
//! - Refuses a zero worker count when `WithWorkerCount` runs (mechanism: `if`
//!   fallback to `num_cpus::get().max(2)`).
//!
//! ## Limits
//!
//! - Named-queue limits are passed to `Scheduler::EchoScheduler::Create` and
//!   enforced for tasks submitted with `SubmitTo`; untagged `Submit` tasks are
//!   not subject to them.
//! - Each named queue's limit is independent of every other named queue's.
//! - A zero `Limit` is refused at `WithQueue` time (before `Build`), leaving
//!   any previously recorded limit for that name intact; covered by
//!   `Test::a_zero_queue_limit_is_refused_and_the_task_still_runs` and
//!   `Test::a_named_queue_limit_gates_concurrency`.
//! - `MUST NOT` start a pool except through `Build`:
//!   `Scheduler::EchoScheduler::Create` is crate-private.

/// A fluent builder for a scheduler pool.
pub struct SchedulerBuilder {
	/// The number of workers to spawn.
	Count: usize,

	/// Named-queue limits, enforced for `Scheduler::EchoScheduler::SubmitTo`.
	Configuration: BBTreeMap<String, Concurrency::SchedulerConcurrency>,
}

pub mod Build;

pub mod Create;

pub mod Default;

pub mod WithQueue;

pub mod WithWorkerCount;

use bbtree::unsync::BBTreeMap;

use super::Concurrency;
