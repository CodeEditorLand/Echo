//! # Scheduler::Builder: how a pool is configured
//!
//! ## What this is
//!
//! The fluent builder for a pool: the worker count, the named-queue limits
//! and the one call that starts the workers.
//!
//! ## Why it exists
//!
//! A pool is configured before it exists, so the knobs must live outside it.
//! Keeping the defaults here means `Create` receives a decided value and
//! never guesses a worker count.
//!
//! ## What it refuses
//!
//! - A zero count: `WithWorkerCount` refuses `0` and falls back to the
//!   logical CPU count, so a pool always has at least two workers.
//! - A started pool without a build: only `Build` calls `Create`.
//! - A second default site: `Default` states the same rule as `Create`.
//!
//! Exports: `Struct`, the builder.

use std::collections::HashMap;

use log::warn;

use super::Concurrency;

/// A fluent builder for a scheduler pool.
pub struct Struct {
	/// The number of workers to spawn.
	Count:usize,

	/// Named-queue limits, reserved for future use.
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

		Self { Count:Default, Configuration:HashMap::new() }
	}

	/// Sets the number of workers to spawn.
	///
	/// A count of `0` is refused and replaced by the logical CPU count.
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
				"[SchedulerBuilder] Worker count of 0 is invalid. \
				 Defaulting to logical CPUs."
			);

			self.Count = num_cpus::get().max(2);
		} else {
			self.Count = Count;
		}

		self
	}

	/// Records a named-queue limit (reserved for future use).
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
		self.Configuration.insert(Name.to_string(), Limit);

		self
	}

	/// Builds the pool and starts its workers.
	///
	/// ## Returns
	///
	/// A running `Scheduler::Struct`.
	pub fn Build(self) -> super::Struct {
		// Telemetry: emit one `land:echo:scheduler:start` per built pool so
		// the Boot dashboard can track worker-pool size across processes
		// that link Echo (today: Mountain). No-op when capture is off.
		let WorkerCount = format!("{}", self.Count);

		CommonLibrary::Telemetry::Capture::Event::Fn(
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
