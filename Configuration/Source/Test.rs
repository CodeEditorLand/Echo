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
//! - Refuses a regression when an assertion fails or `Wait` times out
//!   (mechanism: `assert_eq!` and a bounded `panic!`).
//!
//! ## Limits
//!
//! - `Wait` polls every 5 ms for at most 400 rounds (2 s); a slower machine
//!   fails the test rather than hanging.
//! - Named-queue limit tests hold tasks for 25-50 ms so overlapping runs are
//!   observable; peak-concurrency assertions fail if limits are not enforced.

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, AtomicUsize, Ordering},
};

use crate::{
	Queue::{Prioritized::Trait as _, Priority, StealingQueue},
	Scheduler,
	Task,
};

/// Wait until `Done` is true, or fail after a bounded number of polls.
async fn Wait(Done:impl Fn() -> bool) {

	for _ in 0..400 {
		if Done() {
			return;
		}

		tokio::time::sleep(std::time::Duration::from_millis(5)).await;
	}

	panic!("timed out waiting for the scheduler");
}

#[test]
fn a_task_ranks_its_priority_into_the_queue_level() {

	let High = Task::Struct::Create(async {}, Task::Priority::Enum::High);

	assert_eq!(High.Rank(), Priority::Enum::High);

	let Normal = Task::Struct::Create(async {}, Task::Priority::Enum::Normal);

	assert_eq!(Normal.Rank(), Priority::Enum::Normal);

	let Low = Task::Struct::Create(async {}, Task::Priority::Enum::Low);

	assert_eq!(Low.Rank(), Priority::Enum::Low);
}

#[test]
fn the_queue_creates_one_context_per_worker() {

	let (_Queue, Contexts) = StealingQueue::Struct::<Task::Struct>::Create(3);

	assert_eq!(Contexts.len(), 3);

	for (Index, Context) in Contexts.iter().enumerate() {
		assert_eq!(Context.Identifier, Index);
	}
}

#[tokio::test]
async fn a_submitted_task_runs() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},

		Task::Priority::Enum::Normal,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}

#[tokio::test]
async fn high_priority_runs_before_normal_and_low() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	// Submitted synchronously, before the current-thread runtime polls the
	// worker, so the worker finds all three in its injectors on its first
	// pass and must pick High, then Normal, then Low.
	for (Label, Priority) in [
		(1u8, Task::Priority::Enum::Low),

		(2u8, Task::Priority::Enum::Normal),

		(3u8, Task::Priority::Enum::High),
	] {
		let Order = Order.clone();

		Scheduler.Submit(
			async move {
				Order.lock().expect("order lock").push(Label);
			},

			Priority,
		);
	}

	let Snapshot = Order.clone();

	Wait(|| Snapshot.lock().expect("order lock").len() == 3).await;

	let Seen = Order.lock().expect("order lock").clone();

	assert_eq!(Seen, vec![3, 2, 1]);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn a_zero_worker_count_falls_back_to_a_usable_pool() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(0).Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},

		Task::Priority::Enum::High,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}

#[tokio::test]
async fn stop_is_idempotent() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	Scheduler.Stop().await;

	// The second stop sees the flag already false and returns without waiting.
	Scheduler.Stop().await;
}

#[tokio::test]
async fn a_panicking_task_does_not_kill_its_worker() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	Scheduler.Submit(
		async {
			panic!("intentional task panic");
		},

		Task::Priority::Enum::Normal,
	);

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},

		Task::Priority::Enum::Normal,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}

#[tokio::test]
async fn stop_drains_queued_tasks_before_workers_exit() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let (GateSender, GateReceiver) = tokio::sync::oneshot::channel::<()>();

	let Started = Arc::new(AtomicBool::new(false));

	let StartedMarker = Started.clone();

	Scheduler.Submit(
		async move {
			StartedMarker.store(true, Ordering::SeqCst);

			let _ = GateReceiver.await;
		},

		Task::Priority::Enum::High,
	);

	Wait(|| Started.load(Ordering::SeqCst)).await;

	let Count = Arc::new(AtomicUsize::new(0));

	for _ in 0..3 {
		let Count = Count.clone();

		Scheduler.Submit(
			async move {
				Count.fetch_add(1, Ordering::SeqCst);
			},

			Task::Priority::Enum::Low,
		);
	}

	let StopHandle = tokio::spawn(async move {
		Scheduler.Stop().await;
	});

	// Let Stop flip the flag and start waiting, then release the gate.
	tokio::time::sleep(std::time::Duration::from_millis(25)).await;

	GateSender.send(()).expect("gate receiver");

	StopHandle.await.expect("stop task");

	assert_eq!(Count.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn local_low_batch_does_not_delay_a_high_injector_task() {

	let (Queue, mut Contexts) =
		StealingQueue::Struct::<Task::Struct>::Create(1);

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	let LowOrder = Order.clone();

	Contexts[0].Local.2.push(Task::Struct::Create(
		async move {
			LowOrder.lock().expect("order lock").push(1);
		},

		Task::Priority::Enum::Low,
	));

	let HighOrder = Order.clone();

	Queue.Submit(Task::Struct::Create(
		async move {
			HighOrder.lock().expect("order lock").push(2);
		},

		Task::Priority::Enum::High,
	));

	let Context = Contexts.remove(0);

	let IsRunning = Arc::new(AtomicBool::new(false));

	Scheduler::Worker::Struct::Create(Context, IsRunning).Run().await;

	assert_eq!(*Order.lock().expect("order lock"), vec![2, 1]);
}

#[test]
fn steal_takes_from_a_peer_but_never_from_self() {

	let (_Queue, mut Contexts) =
		StealingQueue::Struct::<Task::Struct>::Create(2);

	Contexts[1]
		.Local
		.0
		.push(Task::Struct::Create(async {}, Task::Priority::Enum::High));

	let Stolen = Contexts[0].Steal(
		&Contexts[0].Share.Injector.0,

		&Contexts[0].Share.Stealer.0,

		&Contexts[0].Local.0,
	);

	let Stolen = Stolen.expect("peer task is stealable");

	assert_eq!(Stolen.Priority, Task::Priority::Enum::High);

	// A task only in this worker's own deque must not be stolen by itself.
	Contexts[0]
		.Local
		.0
		.push(Task::Struct::Create(async {}, Task::Priority::Enum::High));

	let SelfSteal = Contexts[0].Steal(
		&Contexts[0].Share.Injector.0,

		&Contexts[0].Share.Stealer.0,

		&Contexts[0].Local.0,
	);

	assert!(SelfSteal.is_none());
}

#[tokio::test]
async fn many_workers_steal_every_priority_without_losing_tasks() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(4).Build();

	let Count = Arc::new(AtomicUsize::new(0));

	for Index in 0..80usize {
		let Count = Count.clone();

		let Priority = match Index % 3 {
			0 => Task::Priority::Enum::High,

			1 => Task::Priority::Enum::Normal,

			_ => Task::Priority::Enum::Low,
		};

		Scheduler.Submit(
			async move {
				Count.fetch_add(1, Ordering::SeqCst);
			},

			Priority,
		);
	}

	Wait(|| Count.load(Ordering::SeqCst) == 80).await;

	assert_eq!(Count.load(Ordering::SeqCst), 80);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn a_zero_queue_limit_is_refused_and_the_task_still_runs() {

	let mut Scheduler = Scheduler::Builder::Struct::Create()
		.WithWorkerCount(1)
		.WithQueue("zero", Scheduler::Concurrency::Enum::Limit(0))
		.Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.SubmitTo(
		"zero",

		async move {
			Marker.store(true, Ordering::SeqCst);
		},

		Task::Priority::Enum::Normal,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}

#[tokio::test]
async fn a_named_queue_limit_gates_concurrency() {

	let mut Scheduler = Scheduler::Builder::Struct::Create()
		.WithWorkerCount(2)
		.WithQueue("limited", Scheduler::Concurrency::Enum::Limit(1))

		// A later zero limit must be refused without clobbering Limit(1).
		.WithQueue("limited", Scheduler::Concurrency::Enum::Limit(0))
		.Build();

	let Active = Arc::new(AtomicUsize::new(0));

	let Peak = Arc::new(AtomicUsize::new(0));

	let Done = Arc::new(AtomicUsize::new(0));

	for _ in 0..2 {
		let Active = Active.clone();

		let Peak = Peak.clone();

		let Done = Done.clone();

		Scheduler.SubmitTo(
			"limited",

			async move {
				let Now = Active.fetch_add(1, Ordering::SeqCst) + 1;

				Peak.fetch_max(Now, Ordering::SeqCst);

				tokio::time::sleep(std::time::Duration::from_millis(25)).await;

				Active.fetch_sub(1, Ordering::SeqCst);

				Done.fetch_add(1, Ordering::SeqCst);
			},

			Task::Priority::Enum::Normal,
		);
	}

	Wait(|| Done.load(Ordering::SeqCst) == 2).await;

	assert_eq!(Peak.load(Ordering::SeqCst), 1);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn priority_orders_tasks_across_named_queues() {

	let mut Scheduler = Scheduler::Builder::Struct::Create()
		.WithWorkerCount(1)
		.WithQueue("low", Scheduler::Concurrency::Enum::Limit(1))
		.WithQueue("normal", Scheduler::Concurrency::Enum::Unlimited)
		.WithQueue("high", Scheduler::Concurrency::Enum::Limit(2))
		.Build();

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	// Submitted synchronously before the worker is polled: the shared queue
	// must pick High from "high", then Normal from "normal", then Low from
	// "low", regardless of which named queue each task belongs to.
	for (Label, Queue, Priority) in [
		(1u8, "low", Task::Priority::Enum::Low),

		(2u8, "normal", Task::Priority::Enum::Normal),

		(3u8, "high", Task::Priority::Enum::High),
	] {
		let Order = Order.clone();

		Scheduler.SubmitTo(
			Queue,

			async move {
				Order.lock().expect("order lock").push(Label);
			},

			Priority,
		);
	}

	let Snapshot = Order.clone();

	Wait(|| Snapshot.lock().expect("order lock").len() == 3).await;

	assert_eq!(*Order.lock().expect("order lock"), vec![3, 2, 1]);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn named_queue_limits_are_independent() {

	let mut Scheduler = Scheduler::Builder::Struct::Create()
		.WithWorkerCount(4)
		.WithQueue("one", Scheduler::Concurrency::Enum::Limit(1))
		.WithQueue("two", Scheduler::Concurrency::Enum::Limit(2))
		.Build();

	let OneActive = Arc::new(AtomicUsize::new(0));

	let OnePeak = Arc::new(AtomicUsize::new(0));

	let TwoActive = Arc::new(AtomicUsize::new(0));

	let TwoPeak = Arc::new(AtomicUsize::new(0));

	let Done = Arc::new(AtomicUsize::new(0));

	// Both queues are submitted before any worker runs: "one" may run only
	// one task at a time, while "two" must still reach its own cap of two.
	let Queues = vec![
		("one", OneActive.clone(), OnePeak.clone()),

		("two", TwoActive.clone(), TwoPeak.clone()),
	];

	for (Queue, Active, Peak) in Queues {
		for _ in 0..2 {
			let Active = Active.clone();

			let Peak = Peak.clone();

			let Done = Done.clone();

			Scheduler.SubmitTo(
				Queue,

				async move {
					let Now = Active.fetch_add(1, Ordering::SeqCst) + 1;

					Peak.fetch_max(Now, Ordering::SeqCst);

					tokio::time::sleep(std::time::Duration::from_millis(50))
						.await;

					Active.fetch_sub(1, Ordering::SeqCst);

					Done.fetch_add(1, Ordering::SeqCst);
				},

				Task::Priority::Enum::Normal,
			);
		}
	}

	Wait(|| Done.load(Ordering::SeqCst) == 4).await;

	assert_eq!(OnePeak.load(Ordering::SeqCst), 1);

	assert_eq!(TwoPeak.load(Ordering::SeqCst), 2);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn low_priority_is_not_starved_after_a_high_priority_burst() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let HighDone = Arc::new(AtomicUsize::new(0));

	for _ in 0..32 {
		let HighDone = HighDone.clone();

		Scheduler.Submit(
			async move {
				HighDone.fetch_add(1, Ordering::SeqCst);
			},

			Task::Priority::Enum::High,
		);
	}

	let LowRan = Arc::new(AtomicBool::new(false));

	let Marker = LowRan.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},

		Task::Priority::Enum::Low,
	);

	Wait(|| LowRan.load(Ordering::SeqCst)).await;

	assert_eq!(HighDone.load(Ordering::SeqCst), 32);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn stop_abandons_a_stuck_worker_after_the_timeout() {

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Started = Arc::new(AtomicBool::new(false));

	let Marker = Started.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);

			std::future::pending::<()>().await;
		},

		Task::Priority::Enum::Normal,
	);

	Wait(|| Started.load(Ordering::SeqCst)).await;

	let Begin = tokio::time::Instant::now();

	Scheduler.Stop().await;

	let Elapsed = Begin.elapsed();

	assert!(
		Elapsed >= std::time::Duration::from_secs(5),

		"stopped before the worker timeout: {Elapsed:?}"
	);

	let Again = tokio::time::Instant::now();

	Scheduler.Stop().await;

	assert!(Again.elapsed() < std::time::Duration::from_secs(1));
}

#[tokio::test]
async fn in_worker_is_true_inside_a_task_and_false_outside() {

	assert!(!Scheduler::InWorker());

	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Seen = Arc::new(Mutex::new(None::<bool>));

	let Marker = Seen.clone();

	Scheduler.Submit(
		async move {
			*Marker.lock().expect("seen lock") = Some(Scheduler::InWorker());
		},

		Task::Priority::Enum::Normal,
	);

	Wait(|| Seen.lock().expect("seen lock").is_some()).await;

	assert_eq!(*Seen.lock().expect("seen lock"), Some(true));

	assert!(!Scheduler::InWorker());

	Scheduler.Stop().await;
}
