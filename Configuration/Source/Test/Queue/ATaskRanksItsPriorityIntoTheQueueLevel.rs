//! # Echo::Test::Queue::ATaskRanksItsPriorityIntoTheQueueLevel: a task ranks its priority into the queue level

#[test]
fn Fn() {
	let High = Task::EchoTaskRow::Create(
		async {},
		Task::Priority::TaskPriorityEnum::High,
	);

	assert_eq!(High.Rank(), Priority::QueuePriorityEnum::High);

	let Normal = Task::EchoTaskRow::Create(
		async {},
		Task::Priority::TaskPriorityEnum::Normal,
	);

	assert_eq!(Normal.Rank(), Priority::QueuePriorityEnum::Normal);

	let Low = Task::EchoTaskRow::Create(
		async {},
		Task::Priority::TaskPriorityEnum::Low,
	);

	assert_eq!(Low.Rank(), Priority::QueuePriorityEnum::Low);
}

use crate::{
	Queue::{Prioritized::QueuePrioritized as _, Priority},
	Task,
};
