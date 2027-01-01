//! # Scheduler::Builder::WithWorkerCount: set the worker count
//!
//! ## Contract
//!
//! - `Fn(Count) -> Struct`: sets the worker count; a count of `0` is replaced
//!   by the logical CPU count, at least two.
//!
//! ## Limits
//!
//! - Does not start a pool; `Build::Fn` does.

impl super::SchedulerBuilder {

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
}

use log::warn;
