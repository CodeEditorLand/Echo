//! # Queue::Prioritized: what the queue needs to order a task
//!
//! ## Contract
//!
//! - `Trait::Kind: PartialEq + Eq + Copy`: the rank type an implementor states.
//! - `Rank(&self) -> Self::Kind`: returns the rank that picks a deque.
//! - `MUST NOT` compare tasks by value: the queue reads a rank and never orders
//!   two tasks itself.
//!
//! ## Limits
//!
//! - No default rank: every implementor states its own `Kind` (mechanism: trait
//!   requires the associated type).

/// A type the queue can place in a priority deque.
pub trait QueuePrioritized {

	/// The priority value this type ranks itself with.
	type Kind: PartialEq + Eq + Copy;

	/// The priority of this item.
	fn Rank(&self) -> Self::Kind;
}
