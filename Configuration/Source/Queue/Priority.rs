//! # Queue::Priority: which deque a task belongs in
//!
//! ## What this is
//!
//! The three deques the queue keeps: `High`, `Normal` and `Low`.
//!
//! ## Why it exists
//!
//! The queue owns three injectors and three sets of stealers, so it needs a
//! closed set of levels to index them by. This enum is that index and
//! nothing else.
//!
//! ## What it refuses
//!
//! - A fourth level: the three tuples in `Share::Struct` are fixed length, so a
//!   variant without a deque cannot exist.
//! - A string: the level is compared, never parsed or printed.
//!
//! Exports: `Enum`, the deque index.

/// The deque a task is placed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Highest priority; drained before `Normal` and `Low`.
	High,

	/// Default priority for standard work.
	Normal,

	/// Lowest priority; deferred while higher work is available.
	Low,
}
