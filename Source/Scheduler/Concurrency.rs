//! # Scheduler::Concurrency: how many tasks a named queue may run
//!
//! ## What this is
//!
//! The two answers a named queue can give: at most `Limit` tasks, or any
//! number at all.
//!
//! ## Why it exists
//!
//! `Builder::Struct::WithQueue` records a limit per name, and the pool
//! receives the map. A closed enum means the map cannot hold a spelling the
//! pool does not understand.
//!
//! ## What it refuses
//!
//! - A third answer: the set is closed.
//! - A zero limit: `Limit(0)` would starve the queue, so the caller states a
//!   positive count.
//! - A parsed spelling: the value is carried, never rendered.
//!
//! Exports: `Enum`, one named queue's limit.

/// The concurrency allowed for one named queue.
#[derive(Debug, Clone, Copy)]
pub enum Enum {
	/// At most this many tasks run at once.
	Limit(usize),

	/// Any number of tasks may run.
	Unlimited,
}
