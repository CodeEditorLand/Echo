//! # Scheduler::Worker::StealLevel: steal for one priority level
//!
//! ## Contract
//!
//! - `Fn(&self, Injector, Stealers, Local) -> Option<Task::Struct>`: steals one
//!   task for one priority level through the worker's context.
//!
//! ## Limits
//!
//! - Delegates to `Context::Struct::Steal`.

impl super::Struct {

	/// Steals one task for one priority level.
	pub(super) fn StealLevel(
		&self,

		Injector:&crossbeam_deque::Injector<Task::Struct>,

		Stealers:&[crossbeam_deque::Stealer<Task::Struct>],

		Local:&crossbeam_deque::Worker<Task::Struct>,
	) -> Option<Task::Struct> {
		self.Context.Steal(Injector, Stealers, Local)
	}
}

use crate::Task;
