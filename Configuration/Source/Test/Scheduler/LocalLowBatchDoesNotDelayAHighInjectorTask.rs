//! # Echo::Test::Scheduler::LocalLowBatchDoesNotDelayAHighInjectorTask: a local low batch does not delay a high injector task

#[tokio::test]
async fn Fn() {

	let (Queue, mut Contexts) =
		StealingQueue::QueueStealingQueue::<Task::EchoTaskRow>::Create(1);

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	let LowOrder = Order.clone();

	Contexts[0].Local.2.push(Task::EchoTaskRow::Create(
		async move {
			LowOrder.lock().expect("order lock").push(1);
		},

		Task::Priority::TaskPriorityEnum::Low,
	));

	let HighOrder = Order.clone();

	Queue.Submit(Task::EchoTaskRow::Create(
		async move {
			HighOrder.lock().expect("order lock").push(2);
		},

		Task::Priority::TaskPriorityEnum::High,
	));

	Scheduler::Worker::SchedulerWorker::Create(
		Contexts.remove(0),

		Arc::new(AtomicBool::new(false)),
	)
	.Run()
	.await;

	assert_eq!(*Order.lock().expect("order lock"), vec![2, 1]);
}

use std::sync::{Arc, Mutex, atomic::AtomicBool};

use crate::{
	Queue::{Prioritized::QueuePrioritized as _, StealingQueue},
	Scheduler,
	Task,
};
