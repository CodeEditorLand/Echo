//! # Queue: the work-stealing queue system
//!
//! ## Contract
//!
//! - Declares `Prioritized` (the rank seam), `Priority` (the three deque
//!   levels) and `StealingQueue` (the shared handle).
//! - `MUST` stay generic over `Prioritized::QueuePrioritized`, so any type that states a
//!   rank can be queued.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `StealingQueue` owns the queue
//!   and the workers' contexts.
//!
//! Schema index: `Queue` declares its trait, its priority and its queue.

pub mod Prioritized;

pub mod Priority;

pub mod StealingQueue;
