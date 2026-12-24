//! # Echo::Test::Scheduler: scheduler submission, ordering and worker tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `APanickingTaskDoesNotKillItsWorker`,
//!   `ASubmittedTaskRuns`, `AZeroWorkerCountFallsBackToAUsablePool`,
//!   `HighPriorityRunsBeforeNormalAndLow`,
//!   `InWorkerIsTrueInsideATaskAndFalseOutside`,
//!   `LocalLowBatchDoesNotDelayAHighInjectorTask`,
//!   `LowPriorityIsNotStarvedAfterAHighPriorityBurst`,
//!   `ManyWorkersStealEveryPriorityWithoutLosingTasks`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod APanickingTaskDoesNotKillItsWorker;

mod ASubmittedTaskRuns;

mod AZeroWorkerCountFallsBackToAUsablePool;

mod HighPriorityRunsBeforeNormalAndLow;

mod InWorkerIsTrueInsideATaskAndFalseOutside;

mod LocalLowBatchDoesNotDelayAHighInjectorTask;

mod LowPriorityIsNotStarvedAfterAHighPriorityBurst;

mod ManyWorkersStealEveryPriorityWithoutLosingTasks;
