//! # Scheduler::Builder: how a pool is configured
//!
//! ## Contract
//!
//! - `Create() -> Self` and `Default() -> Self`: a builder whose count is
//!   `num_cpus::get().max(2)`.
//! - `WithWorkerCount(Count: usize) -> Self`: sets the worker count; a count of
//!   `0` is replaced by the logical CPU count, at least two.
//! - `WithQueue(Name: &str, Limit: Concurrency::Enum) -> Self`: records a
//!   named-queue limit; a zero `Limit` is refused and not recorded.
//! - `Build(self) -> super::Struct`: emits the `land:echo:scheduler:start`
//!   telemetry event and starts the pool.
//! - Refuses a zero worker count when `WithWorkerCount` runs (mechanism: `if`
//!   fallback to `num_cpus::get().max(2)`).
//!
//! ## Limits
//!
//! - Named-queue limits are passed to `Scheduler::Struct::Create` and enforced
//!   for tasks submitted with `SubmitTo`; untagged `Submit` tasks are not
//!   subject to them.
//! - Each named queue's limit is independent of every other named queue's.
//! - A zero `Limit` is refused at `WithQueue` time (before `Build`), leaving
//!   any previously recorded limit for that name intact; covered by
//!   `Test::a_zero_queue_limit_is_refused_and_the_task_still_runs` and
//!   `Test::a_named_queue_limit_gates_concurrency`.
//! - `MUST NOT` start a pool except through `Build`:
//!   `Scheduler::Struct::Create` is crate-private.

use std::collections::HashMap;

use log::warn;

use super::Concurrency;

/// A fluent builder for a scheduler pool.
pub struct Struct {

	/// The number of workers to spawn.
	Count:usize,

	/// Named-queue limits, enforced for `Scheduler::Struct::SubmitTo`.
	Configuration:HashMap<String, Concurrency::Enum>,
}

impl Struct {

	/// Creates a builder with system-appropriate defaults.
	///
	/// ## Returns
	///
	/// A builder whose count is the logical CPU count, at least two.
	pub fn Create() -> Self {
		let Default = num_cpus::get().max(2);

		Self { Configuration:HashMap::new(), Count:Default }
	}

	/// Sets the number of workers to spawn.
	///
	/// A count of `0` is refused and replaced by the logical CPU count, at
	/// least two.
	///
	/// ## Parameters
	///
	/// * `Count` - Number of workers to spawn.
	///
	/// ## Returns
	///
	/// The builder, for chaining.
	pub fn WithWorkerCount(mut self, Count:usize) -> Self {
		if Count == 0 {
			warn!(
				"[SchedulerBuilder] Worker count of 0 is invalid. Defaulting \
				 to logical CPUs."
			);

			self.Count = num_cpus::get().max(2);
		} else {
			self.Count = Count;
		}

		self
	}

	/// Records a named-queue limit.
	///
	/// A zero `Limit` is refused: the builder warns and leaves any existing
	/// entry for `Name` unchanged.
	///
	/// ## Parameters
	///
	/// * `Name` - Queue name.
	/// * `Limit` - The limit for that queue.
	///
	/// ## Returns
	///
	/// The builder, for chaining.
	pub fn WithQueue(mut self, Name:&str, Limit:Concurrency::Enum) -> Self {
		match Limit {
			Concurrency::Enum::Limit(0) => {
				warn!(
					"[SchedulerBuilder] Named queue '{}' has a zero \
					 concurrency limit; ignoring it.",
					Name
				);
			},

			_ => {
				self.Configuration.insert(Name.to_string(), Limit);
			},
		}

		self
	}

	/// Builds the pool and starts its workers.
	///
	/// # Panics
	///
	/// Panics when called outside a Tokio runtime, because the pool spawns
	/// its workers with `tokio::spawn`.
	///
	/// ## Returns
	///
	/// A running `Scheduler::Struct`.
	pub fn Build(self) -> super::Struct {
		// Telemetry: emit one `land:echo:scheduler:start` event per built
		// pool with its worker count; a no-op when telemetry is disabled.
		let WorkerCount = format!("{}", self.Count);

		Common::Telemetry::Capture::Event::Fn(
			"land:echo:scheduler:start",

			Some(vec![("worker_count", WorkerCount.as_str())]),
		);

		super::Struct::Create(self.Count, self.Configuration)
	}

	/// The builder a pool starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self { Self::Create() }
}
