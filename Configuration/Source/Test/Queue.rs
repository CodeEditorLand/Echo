//! # Echo::Test::Queue: queue ranking, context and stealing tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `ATaskRanksItsPriorityIntoTheQueueLevel`,
//!   `StealTakesFromAPeerButNeverFromSelf`,
//!   `TheQueueCreatesOneContextPerWorker`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod ATaskRanksItsPriorityIntoTheQueueLevel;

mod StealTakesFromAPeerButNeverFromSelf;

mod TheQueueCreatesOneContextPerWorker;
