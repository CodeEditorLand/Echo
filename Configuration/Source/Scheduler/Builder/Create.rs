//! # Scheduler::Builder::Create: default builder
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: creates a builder with system-appropriate defaults; its
//!   count is the logical CPU count, at least two.
//!
//! ## Limits
//!
//! - Does not start a pool; `Build::Fn` does.

impl super::SchedulerBuilder {
	/// Creates a builder with system-appropriate defaults.
	///
	/// ## Returns
	///
	/// A builder whose count is the logical CPU count, at least two.
	pub fn Create() -> Self {
		let Default = num_cpus::get().max(2);

		Self { Configuration: BBTreeMap::new(), Count: Default }
	}
}

use bbtree::unsync::BBTreeMap;
