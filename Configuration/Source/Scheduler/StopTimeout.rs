//! # Scheduler::StopTimeout: per-worker shutdown bound
//!
//! ## Contract
//!
//! - `Const: Duration = Duration::from_secs(5)`: maximum time `Stop` waits for
//!   one worker handle before it warns, drops that handle and continues
//!   shutting down.
//!
//! ## Limits
//!
//! - Read only by `Stop`.

/// Maximum time `Stop` waits for one worker handle before it warns, drops
/// that handle and continues shutting down. A single stuck worker must not
/// block shutdown.
///
/// Implementation detail: `StopTimeout` is read only by `Stop`.
pub(super) const Const: Duration = Duration::from_secs(5);

use std::time::Duration;
