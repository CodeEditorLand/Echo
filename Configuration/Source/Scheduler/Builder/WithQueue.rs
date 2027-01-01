//! # Scheduler::Builder::WithQueue: record a named-queue limit
//!
//! ## Contract
//!
//! - `Fn(Name, Limit) -> Struct`: records a named-queue limit; a zero `Limit`
//!   is refused and not recorded.
//!
//! ## Limits
//!
//! - A zero limit leaves any existing entry for `Name` unchanged.

impl super::SchedulerBuilder {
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
	pub fn WithQueue(
		mut self,

		Name: &str,

		Limit: Concurrency::SchedulerConcurrency,
	) -> Self {
		match Limit {
			Concurrency::SchedulerConcurrency::Limit(0) => {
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
}

use log::warn;

use super::super::Concurrency;
