//! # Queue: the work-stealing queue system
//!
//! ## What this is
//!
//! The generic queue behind the scheduler: one global injector and one local
//! deque per priority level, and the steal that moves a batch from a busy
//! worker to an idle one.
//!
//! ## Why it exists
//!
//! The pool needs somewhere to submit to and a way for a worker to find work
//! nobody else is running. Both live here, generic over any task type that
//! can rank itself, so the queue is usable outside the pool.
//!
//! ## What it refuses
//!
//! - A task without a rank: `Prioritized::Trait` is the bound, so an unordered
//!   type cannot be submitted.
//! - A shared local deque: `StealingQueue::Context` owns the worker-local
//!   deques and is moved, never cloned.
//! - A busy wait: an empty queue answers `None` and the worker yields.
//!
//! Schema index: `Queue` declares its trait, its priority and its queue.

pub mod Prioritized;

pub mod Priority;

pub mod StealingQueue;
