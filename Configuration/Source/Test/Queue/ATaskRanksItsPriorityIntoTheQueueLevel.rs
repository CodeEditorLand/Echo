//! # Echo::Test::Queue::ATaskRanksItsPriorityIntoTheQueueLevel: a task ranks its priority into the queue level

#[test]
fn Fn() {
	let High = Task::Struct::Create(async {}, Task::Priority::Enum::High);

	assert_eq!(High.Rank(), Priority::Enum::High);

	let Normal = Task::Struct::Create(async {}, Task::Priority::Enum::Normal);

	assert_eq!(Normal.Rank(), Priority::Enum::Normal);

	let Low = Task::Struct::Create(async {}, Task::Priority::Enum::Low);

	assert_eq!(Low.Rank(), Priority::Enum::Low);
}

use crate::Queue::Prioritized::Trait as _;

use crate::Queue::Priority;

use crate::Task;
