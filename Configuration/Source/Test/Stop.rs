//! # Echo::Test::Stop: scheduler stop and drain tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `StopAbandonsAStuckWorkerAfterTheTimeout`,
//!   `StopDrainsQueuedTasksBeforeWorkersExit`, `StopIsIdempotent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod StopAbandonsAStuckWorkerAfterTheTimeout;

mod StopDrainsQueuedTasksBeforeWorkersExit;

mod StopIsIdempotent;
