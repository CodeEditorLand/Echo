//! # Echo::Test::Queue::StealTakesFromAPeerButNeverFromSelf: a worker steals from a peer but never from itself

#[test]
fn Fn() {

	let (_Queue, mut Contexts) =
		StealingQueue::QueueStealingQueue::<Task::EchoTaskRow>::Create(2);

	Contexts[1]
		.Local
		.0
		.push(Task::EchoTaskRow::Create(async {}, Task::Priority::TaskPriorityEnum::High));

	assert_eq!(
		Contexts[0]
			.Steal(
				&Contexts[0].Share.Injector.0,

				&Contexts[0].Share.Stealer.0,

				&Contexts[0].Local.0,
			)
			.expect("peer task is stealable")
			.Priority,

		Task::Priority::TaskPriorityEnum::High
	);

	// A task only in this worker's own deque must not be stolen by itself.
	Contexts[0]
		.Local
		.0
		.push(Task::EchoTaskRow::Create(async {}, Task::Priority::TaskPriorityEnum::High));

	assert!(
		Contexts[0]
			.Steal(
				&Contexts[0].Share.Injector.0,

				&Contexts[0].Share.Stealer.0,

				&Contexts[0].Local.0,
			)
			.is_none()
	);
}

use crate::{
	Queue::{Prioritized::QueuePrioritized as _, StealingQueue},
	Task,
};
