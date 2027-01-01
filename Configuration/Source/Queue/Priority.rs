//! # Queue::Priority: which deque a task belongs in
//!
//! ## Contract
//!
//! - `Enum { High, Normal, Low }`: the closed set of deque levels, highest
//!   first.
//! - `MUST NOT` admit a fourth level: the three tuples in `Share::StealingQueueShare` are
//!   fixed length (mechanism: type).
//!
//! ## Limits
//!
//! - Carries no text: the level is compared, never parsed or printed.

/// The deque a task is placed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuePriorityEnum {

	/// Highest priority; drained before `Normal` and `Low`.
	High,

	/// Normal priority for standard work.
	Normal,

	/// Lowest priority; deferred while higher work is available.
	Low,
}
