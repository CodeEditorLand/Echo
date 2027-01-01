//! # Queue::StealingQueue: the queue a caller submits to
//!
//! ## Contract
//!
//! - `Create::Fn(Count: usize) -> (Self,
//!   Vec<Context::StealingQueueContextRow<TTask>>)`: builds one injector and
//!   one set of stealers per priority level and one `Context` per worker, in
//!   index order.
//! - `Submit::Fn(&self, Task: TTask) -> ()`: pushes `<Task>` to the injector
//!   its `Rank` names and notifies one idle worker.
//! - `MUST` place every accepted task in exactly one injector.
//! - `MUST NOT` let the caller choose a deque: the target follows `Task.Rank()`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - `MUST NOT` share the local deques: they leave only through
//!   `Context::StealingQueueContextRow`, which is moved into one worker.
//! - The shared half is behind one `Arc`; `Struct<TTask>` is a handle, not the
//!   queue storage.

/// A generic, priority-aware, work-stealing queue.
pub struct QueueStealingQueue<
	TTask: Prioritized::QueuePrioritized<Kind = Priority::QueuePriorityEnum>,
> {
	/// The components every thread shares.
	Share: Arc<Share::StealingQueueShare<TTask>>,
}

pub mod Context;

pub mod Create;

pub mod Share;

pub mod Submit;

pub mod Wake;

use std::sync::Arc;

use super::{Prioritized, Priority};
