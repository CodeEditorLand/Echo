//! # Echo::Test::NamedQueues: named-queue limit and ordering tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `ANamedQueueLimitGatesConcurrency`,
//!   `AZeroQueueLimitIsRefusedAndTheTaskStillRuns`,
//!   `NamedQueueLimitsAreIndependent`,
//!   `PriorityOrdersTasksAcrossNamedQueues`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod ANamedQueueLimitGatesConcurrency;

mod AZeroQueueLimitIsRefusedAndTheTaskStillRuns;

mod NamedQueueLimitsAreIndependent;

mod PriorityOrdersTasksAcrossNamedQueues;
