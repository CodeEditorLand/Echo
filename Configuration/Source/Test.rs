//! # Echo::Test: tests for the Echo queue and scheduler
//!
//! ## Contract
//!
//! - `MUST` pin the crate's ordering and refusal promises: a task's rank maps
//!   to its deque, `High` runs before `Normal` before `Low`, priority order
//!   holds across named queues, a submitted task runs, a zero worker count
//!   still yields a usable pool, `Stop` is idempotent, a zero queue limit is
//!   refused without clobbering an existing limit, and each named queue
//!   enforces its own limit independently of other named queues.
//! - Refuses a regression when an assertion fails or `Support::Wait` times out
//!   (mechanism: `assert_eq!` and a bounded `panic!`).
//!
//! ## Limits
//!
//! - `Support::Wait` polls every 5 ms for at most 400 rounds (2 s); a slower
//!   machine fails the test rather than hanging.
//! - Named-queue limit tests hold tasks for 25-50 ms so overlapping runs are
//!   observable; peak-concurrency assertions fail if limits are not enforced.
//!
//! Schema index: this file declares the semantic category routers
//! `NamedQueues`, `Queue`, `Scheduler` and `Stop`, plus `Support`, and holds
//! no test of its own.

mod NamedQueues;

mod Queue;

mod Scheduler;

mod Stop;

mod Support;
