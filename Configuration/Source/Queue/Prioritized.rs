//! # Queue::Prioritized: what the queue needs to order a task
//!
//! ## What this is
//!
//! The one method the queue calls on a task: `Rank`, which names the deque
//! the task belongs in, and the associated `Kind` that spells the rank.
//!
//! ## Why it exists
//!
//! The queue is generic over the task, so it cannot know the task's own
//! priority type. This trait is the seam: any type that can state a rank is
//! a type the queue can hold.
//!
//! ## What it refuses
//!
//! - An ordering: the queue never compares two tasks by value, it reads a rank
//!   and picks a deque.
//! - A default rank: every implementor states its own `Kind`.
//!
//! Exports: `Trait`, the rank seam.

/// A type the queue can place in a priority deque.
pub trait Trait {
	/// The priority value this type ranks itself with.
	type Kind: PartialEq + Eq + Copy;

	/// The priority of this item.
	fn Rank(&self) -> Self::Kind;
}
