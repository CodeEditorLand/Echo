# [`Echo`][Echo] 📣 Deep Dive

[`Echo`][Echo] 📣 is the bounded work-stealing task scheduler for
[`Land`][Land] 🏞️. This document goes beyond [Architecture.md][EchoArch] into
the task, queue, scheduler and worker modules, the priority and named-queue
rules, ownership and shutdown, the assembly and boundary gates, the test suite
and the cost model.

The crate root is `Configuration/Source/Library.rs`; the manifest is
`Cargo.toml`; the build script is `Configuration/Build.rs`.
[`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI; builds are
single-Variant through `Maintain Build --Variant <name>` or
`Maintain Build --Profile <name>`. [`Echo`][Echo] 📣 has no shell scripts of its
own.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Design Principles](#design-principles)
3. [Task Module](#task-module)
4. [Queue Module](#queue-module)
5. [Scheduler Module](#scheduler-module)
6. [Worker Loop](#worker-loop)
7. [Priority-Based Execution](#priority-based-execution)
8. [Named-Queue Limits](#named-queue-limits)
9. [Memory and Ownership](#memory-and-ownership)
10. [Assembly and Boundary](#assembly-and-boundary)
11. [Tests](#tests)
12. [Performance Model](#performance-model)
13. [Usage Patterns](#usage-patterns)
14. [Related Documentation](#related-documentation)

---

## Overview 📋

[`Echo`][Echo] 📣 is two layers plus a worker pool:

| Layer       | Owner                                                                  | Responsibility                                                                  |
| ----------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `Task`      | `Configuration/Source/Task.rs`                                         | One schedulable unit: a boxed future and its priority                           |
| `Queue`     | `Configuration/Source/Queue.rs`                                        | Generic priority-aware work-stealing queue over `Prioritized::QueuePrioritized` |
| `Scheduler` | `Configuration/Source/Scheduler.rs`                                    | Worker pool, builder, named-queue limits, stop flag and in-worker marker        |
| Scaffolding | `Configuration/Source/Assembly.rs`, `Configuration/Source/Boundary.rs` | Composite assembly declaration and product-plane boundary gate                  |

[`Echo`][Echo] 📣 is consumed by [`Mountain`][Mountain] ⛰️.
[`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` holds a shared
`Arc<Echo::Scheduler::EchoScheduler>` and submits effect work to it at
`Priority::Normal`, or applies the effect inline when
`Echo::Scheduler::InWorker::Fn()` is true.

---

## Design Principles 🏛️

| Principle                  | Description                                                                                                                                                                                         | Key Components                                                                                                        |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| **Work Stealing**          | Lock-free `crossbeam-deque` structures with random peer starts keep workers productive. Idle workers pull from the global injector and then from peers' local deques.                               | `Queue::StealingQueue::QueueStealingQueue`, `Scheduler::Worker::SchedulerWorker`                                      |
| **Priority Scheduling**    | Three closed priority tiers (`High`, `Normal`, `Low`) index three injectors and three local deques. `Queue::Prioritized::QueuePrioritized` decouples rank assignment from the queue implementation. | `Task::Priority::TaskPriorityEnum`, `Queue::Prioritized::QueuePrioritized`                                            |
| **Structured Concurrency** | A supervised pool with explicit startup (`Build`) and bounded shutdown (`Stop`, five seconds per worker, idempotent, `Drop` signals). The pool owns its queue and handles together.                 | `Scheduler::EchoScheduler`, `Scheduler::Builder::SchedulerBuilder`                                                    |
| **Decoupling**             | The generic queue knows nothing about Tokio workers or [`Mountain`][Mountain] ⛰️; the scheduler owns the pool and the concrete task type.                                                           | `Queue::StealingQueue::QueueStealingQueue<TTask>`, `Task::EchoTaskRow`, `Scheduler::EchoScheduler`                    |
| **Composability**          | `Submit` accepts any `Future<Output = ()> + Send + 'static`, so the pool accepts any asynchronous `Rust` work.                                                                                      | `Task::EchoTaskRow`, `Scheduler::EchoScheduler::Submit`                                                               |
| **Panic Isolation**        | A task panic is caught at the poll boundary, logged and does not terminate its worker.                                                                                                              | `Scheduler::Worker::Guarded`                                                                                          |
| **Explicit Refusal**       | A zero worker count, a fourth priority level, a shared local deque and a propagated join error are each refused or warned about by name instead of guessed at.                                      | `Scheduler::Builder::SchedulerBuilder`, `Scheduler::EchoScheduler`, `StealingQueue::Context::StealingQueueContextRow` |

---

## Task Module 📦

`Task::EchoTaskRow` is the unit of work:

```rust
pub struct Struct {
    /// The operation a worker will await.
    pub Operation: Operation::TaskOperationType,

    /// The priority that decides the deque this task enters.
    pub Priority: Priority::TaskPriorityEnum,
}
```

- `Task::Operation::TaskOperationType` is
  `Pin<Box<dyn Future<Output = ()> + Send>>`.
- `Task::EchoTaskRow::Create<F>(Operation, Priority)` accepts only
  `F: Future<Output = ()> + Send + 'static` and boxes and pins the future.
- `Task::Priority::TaskPriorityEnum` is `High`, `Normal` or `Low`; it derives
  `PartialOrd`/`Ord` and carries no default, so every task states its priority
  at construction.
- `Task::ImplPrioritized` maps `Task::Priority::TaskPriorityEnum` to
  `Queue::Priority::TaskPriorityEnum` through a one-to-one `match`.
- A task reports nothing: its output is `()`. A task carries no metadata beyond
  its operation and priority; failures are handled inside the task, and a panic
  is isolated by `Scheduler::Worker::Execute`.

`Task::Priority::TaskPriorityEnum` and `Queue::Priority::TaskPriorityEnum` are
separate closed enums; the queue reads the task's rank through
`Prioritized::QueuePrioritized` and never compares two task values itself.

---

## Queue Module 🗃️

### The Rank Seam 🏷️

```rust
pub trait Trait {
    type Kind: PartialEq + Eq + Copy;
    fn Rank(&self) -> Self::Kind;
}
```

`Queue::StealingQueue::QueueStealingQueue<TTask>` is generic over
`TTask: Prioritized::QueuePrioritized<Kind = Priority::QueuePriorityEnum>`. The
queue reads `Rank()` and places the task; it does not order tasks by value.

### Shared and Local Halves 🧱

`StealingQueue::QueueStealingQueue<TTask>` is a handle over
`Arc<Share::StealingQueueShare<TTask>>`. `Share::StealingQueueShare` holds:

- `Injector`: three global multi-producer queues, one per priority level, in
  `High`, `Normal`, `Low` order;
- `Stealer`: three `Vec<Stealer<TTask>>`, one per worker per level;
- `Wake`: a `tokio::sync::Notify`.

`Context::StealingQueueContextRow<TTask>` is one worker's half:

- `Identifier`: the worker index; a steal skips its own index;
- `Local`: three `crossbeam_deque::Worker<TTask>` FIFO deques, in `High`,
  `Normal`, `Low` order;
- `Share`: the `Arc<Share::StealingQueueShare<TTask>>`.

`crossbeam_deque::Worker` is not shareable.
`StealingQueue::QueueStealingQueue::Create` builds one `Worker::new_fifo()` and
its `Stealer` per worker per level, bundles the shared half in one `Arc`, and
returns the handle plus one `Context` per worker in index order. The contexts
are moved into the workers and never cloned.

### Submission, Wake and Steal 🔄

```rust
pub fn Submit(&self, Task: TTask) {
    match Task.Rank() {
        Priority::QueuePriorityEnum::High => self.Share.Injector.0.push(Task),
        Priority::QueuePriorityEnum::Normal => self.Share.Injector.1.push(Task),
        Priority::QueuePriorityEnum::Low => self.Share.Injector.2.push(Task),
    }

    self.Share.Wake.notify_one();
}
```

`StealingQueue::QueueStealingQueue::Submit` is thread-safe and callable from any
context. The target injector follows `Task.Rank()`; the caller does not choose a
deque. `Wake` (used by shutdown) calls `notify_waiters()` and leaves one permit
with `notify_one()`.

`Context::StealingQueueContextRow::Steal` for one level:

1. calls `Injector.steal_batch_and_pop(Local)` in a loop; `Steal::Success`
   returns the task, `Steal::Empty` falls through, `Steal::Retry` retries;
2. if there are no peers (`Stealers.len() <= 1`), returns `None`;
3. otherwise picks a random start in `0..Count` and walks every peer once,
   skipping `self.Identifier`;
4. on each peer, `Stealer.steal_batch_and_pop(Local)` follows the same
   `Success`/`Empty`/`Retry` loop.

```mermaid
graph TB
    subgraph Shared["Share::StealingQueueShare (Arc)"]
        IH["High injector"]
        IN["Normal injector"]
        IL["Low injector"]
        SH["High stealers"]
        SN["Normal stealers"]
        SL["Low stealers"]
        WAKE["Notify"]
    end
    subgraph Local["Context::StealingQueueContextRow (one per worker)"]
        LH["High local FIFO deque"]
        LN["Normal local FIFO deque"]
        LL["Low local FIFO deque"]
    end
    SUBMIT["Submit(task)"] -->|"Rank()"| IH
    SUBMIT --> IN
    SUBMIT --> IL
    IH -->|"steal_batch_and_pop"| LH
    IN -->|"steal_batch_and_pop"| LN
    IL -->|"steal_batch_and_pop"| LL
    SH -->|"steal_batch_and_pop"| LH
    SN -->|"steal_batch_and_pop"| LN
    SL -->|"steal_batch_and_pop"| LL
    SUBMIT -->|"notify_one"| WAKE
```

---

## Scheduler Module 🎛️

`Scheduler::EchoScheduler` owns the pool:

```rust
pub struct Struct {
    Queue: StealingQueue::QueueStealingQueue<Task::EchoTaskRow>,
    WorkerHandles: Vec<JoinHandle<()>>,
    IsRunning: Arc<AtomicBool>,
    QueueLimits: HashMap<String, Arc<Semaphore>>,
}
```

### Builder 🧰

`Scheduler::Builder::SchedulerBuilder` has two fields: the worker count and a
map of named-queue limits.

| Method                   | Behaviour                                                                                                                            |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ |
| `Create()` / `Default()` | Count is `num_cpus::get().max(2)`; no named queues                                                                                   |
| `WithWorkerCount(Count)` | Sets the count; `0` is refused and replaced by `num_cpus::get().max(2)`                                                              |
| `WithQueue(Name, Limit)` | Records a named-queue limit; `Limit(0)` is refused with a warning and leaves any existing entry for `Name` unchanged                 |
| `Build()`                | Emits `land:echo:scheduler:start` with the `worker_count` attribute, then calls the crate-private `Scheduler::EchoScheduler::Create` |

`Build` is the only way to start a pool. It panics when called outside a Tokio
runtime because each worker is spawned with `tokio::spawn`.

### Creation 🏗️

`Scheduler::EchoScheduler::Create(WorkerCount, Configuration)`:

1. creates `IsRunning` as an `AtomicBool` set to `true`;
2. calls
   `StealingQueue::QueueStealingQueue::<Task::EchoTaskRow>::Create(WorkerCount)`
   to get the queue handle and one `Context` per worker;
3. spawns one Tokio task per context, each running
   `Worker::SchedulerWorker::Create(Context, IsRunning).Run().await`;
4. builds one `Arc<Semaphore>` per named queue with a finite `Limit`; a
   `Limit(0)` is warned about and ignored; `Unlimited` records nothing.

Workers are Tokio tasks, not OS threads. `Worker::SchedulerWorker` is the loop
state; the `JoinHandle` vector is what `Stop` drains.

### Submission Methods 📮

```rust
pub fn Submit<F>(&self, Operation: F, Priority: Task::Priority::TaskPriorityEnum)
where
    F: Future<Output = ()> + Send + 'static,
{
    self.Queue.Submit(Task::EchoTaskRow::Create(Operation, Priority));
}
```

`SubmitTo(Name, Operation, Priority)` behaves like `Submit` when `Name` is
unknown or configured as `Unlimited`. When the name has a finite limit, it wraps
the operation so the task holds one owned semaphore permit for its whole run; a
closed semaphore is warned about and the task is dropped.

### In-Worker Marker 🧭

`Scheduler::InWorker::Fn() -> bool` reads a `tokio::task_local!` marker.
`Scheduler::RunInside::Fn(Future)` sets the marker while a future runs;
`Worker::Execute` runs each task inside `RunInside`. [`Mountain`][Mountain] ⛰️'s
`ApplicationRunTime` uses the marker to apply a nested effect inline rather than
submitting it to the same bounded pool.

---

## Worker Loop ⚙️

`Scheduler::Worker::Run` loops:

```rust
loop {
    let Running = self.IsRunning.load(Ordering::Relaxed);

    match self.NextTask() {
        Some(Task) => {
            Self::Execute(self.Context.Identifier, Task).await;
        },
        None => {
            if !Running {
                break;
            }

            let _ = timeout(
                Duration::from_millis(5),
                self.Context.Share.Wake.notified(),
            )
            .await;
        },
    }
}
```

- `NextTask` checks the levels in `High`, `Normal`, `Low` order. Within each
  level it pops the local deque first, then steals through `StealLevel`.
- `Execute` wraps the task future in `Guarded::WorkerGuarded`, whose `Future`
  output is `Result<(), Box<dyn Any + Send>>`. A panic is caught at the poll
  boundary, warned about with the worker index and the panic payload, and the
  worker continues with the next task.
- An idle worker waits up to 5 ms on `Share.Wake`; a submission calls
  `notify_one`, so an idle worker starts the next task without waiting for the
  timeout.
- When `IsRunning` is false and no task is left at any level, the worker exits.
  `Stop` bounds that drain with `StopTimeout::Const`.

```mermaid
sequenceDiagram
    participant Submit as Scheduler::EchoScheduler
    participant Q as StealingQueue
    participant W as Worker
    participant G as Guarded future

    Submit->>Q: Submit(task)
    Q->>Q: push to injector by Rank(), notify_one
    W->>Q: NextTask(): local High, steal High, local Normal, steal Normal, local Low, steal Low
    Q-->>W: task
    W->>G: RunInside(Guarded { Operation })
    G-->>W: Ok(()) or Err(panic payload)
    W->>W: warn on panic, continue
```

---

## Priority-Based Execution 📊

```mermaid
sequenceDiagram
    participant App as Caller
    participant Sched as Scheduler
    participant HighQ as High injector
    participant NormalQ as Normal injector
    participant LowQ as Low injector
    participant Worker as Worker

    App->>Sched: Submit(task, High)
    Sched->>HighQ: push
    App->>Sched: Submit(task, Normal)
    Sched->>NormalQ: push
    App->>Sched: Submit(task, Low)
    Sched->>LowQ: push

    Worker->>Worker: local High pop, then steal High
    Worker->>Worker: local Normal pop, then steal Normal
    Worker->>Worker: local Low pop, then steal Low
    Worker->>Worker: execute task
```

The order is fixed in `Configuration/Source/Scheduler/Worker/NextTask.rs`. A
worker holding a low-priority local batch cannot delay a high-priority task
sitting in an injector or a peer deque. A high-priority burst does not starve
low-priority work: the test suite asserts both properties
(`LocalLowBatchDoesNotDelayAHighInjectorTask` and
`LowPriorityIsNotStarvedAfterAHighPriorityBurst`).

| Priority | Meaning                                                      |
| -------- | ------------------------------------------------------------ |
| `High`   | Highest priority; drained before `Normal` and `Low`          |
| `Normal` | Standard priority; neither time-critical nor background work |
| `Low`    | Background work; deferred while higher work is available     |

---

## Named-Queue Limits 🚦

A named queue is an optional concurrency cap, not a separate priority level.
`SubmitTo` reads the named queue's `Arc<Semaphore>`; a finite limit wraps the
operation in an `async move` that acquires an owned permit and then awaits the
operation. The permit is held for the whole run, so the task occupies its worker
while it waits for a permit.

- Each named queue owns its own semaphore; a limit on one queue never gates
  another queue.
- Priority ordering is global across named queues: a `High` task from one named
  queue is drained before `Normal` or `Low` tasks from any other.
- Untagged `Submit` tasks are not subject to named-queue limits.
- `Limit(0)` is refused at `WithQueue` time and skipped defensively in `Create`;
  the test suite asserts that a zero limit is refused and the task still runs.
- A closed semaphore is warned about and the task is dropped.

```mermaid
graph LR
    S["Scheduler::Struct"] --> L1["Semaphore for 'index'<br/>Limit(2)"]
    S --> L2["Semaphore for 'search'<br/>Limit(1)"]
    S --> U["No semaphore<br/>Unlimited / unknown"]
    T1["SubmitTo('index', task)"] --> L1
    T2["SubmitTo('search', task)"] --> L2
    T3["SubmitTo('other', task)"] --> U
    T4["Submit(task)"] --> U
```

---

## Memory and Ownership 🧠

- **Task:** `Task::EchoTaskRow::Create` performs one `Box::pin` on the future.
  The task stores the boxed future and its priority; there is no object pooling,
  arena allocation or cache-prefetch machinery.
- **Queue:** `Share::StealingQueueShare` is behind one `Arc`; the handle is
  cheap to clone. `Context::StealingQueueContextRow` owns the three
  `crossbeam_deque::Worker` deques and is moved, never cloned, into its worker.
  The local deques are never shared.
- **Scheduler:** the pool owns its `StealingQueue` handle and its
  `Vec<JoinHandle<()>>`. `Stop` drains the handles; a timed-out handle is
  dropped and the remaining workers are still awaited.
- **Panic isolation:** `Guarded::WorkerGuarded` wraps one operation future; its
  output is `Result<(), Box<dyn Any + Send>>`.
- **Shutdown:** `Stop` waits at most `StopTimeout::Const` (5 s) per worker.
  `Drop` without `Stop` only flips the flag, warns and wakes the workers; it
  does not await them.

---

## Assembly and Boundary 🧭

`Configuration/Source/Assembly.rs` declares the [`Echo`][Echo] 📣 assembly through
`Compositional::Element_Assembly!`:

| Material    | Division | Operation | Input → Output |
| ----------- | -------- | --------- | -------------- |
| `Task`      | Motion   | Enqueue   | job → task     |
| `Queue`     | Motion   | Schedule  | task → task    |
| `Scheduler` | Motion   | Invoke    | task → unit    |

The assembly requires `clock` and provides `scheduler`. `Test/Assembly.rs`
expands `Compositional::Element_Assembly_Test!(Echo, "Echo")` and checks that
the graph folds and validates.

`Configuration/Source/Boundary.rs` delegates every rule to `Common::Boundary`:

- `Boundary::Check::Fn(EchoRoot)` is the hard gate and refuses as
  `echo_boundary refused: <detail>`.
- `Boundary::Report::Fn(EchoRoot)` scans the [`Echo`][Echo] 📣 tree with the
  silent-null scan enabled.
- `Configuration/Source/Boundary/Constants.rs` re-exports views of
  `Common::Boundary::FORBIDDEN_DEPS` and `Common::Boundary::FORBIDDEN_TOKENS`;
  [`Echo`][Echo] 📣 owns no second list.
- `Configuration/Source/Boundary/Scan.rs` delegates `Scan_Text`, `Deps_Of` and
  `Facades_Of` to `Common::Boundary`.
- The gate scans text, not a Rust AST; line comments outside string and char
  literals are stripped. [`Echo`][Echo] 📣 has no generated tree, so the gate
  does not read [Water][Water] 💧 ledgers.

`Test/Boundary.rs` runs the shared boundary tests for the [`Echo`][Echo] 📣 tree.

---

## Tests 🧪

[`Echo`][Echo] 📣 has two test homes: `Configuration/Source/Test/` is the
`cfg(test)` unit suite, and `Test/` holds the Cargo integration targets declared
in `Cargo.toml`.

| Test path                                  | Covers                                                                                                                                                                                                                                                                                                                                    |
| ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Test/Assembly.rs`                         | Assembly graph folds and validates (`Compositional::Element_Assembly_Test!(Echo, "Echo")`)                                                                                                                                                                                                                                                |
| `Test/Boundary.rs`                         | Product-plane boundary gate tests                                                                                                                                                                                                                                                                                                         |
| `Configuration/Source/Test/NamedQueues.rs` | `ANamedQueueLimitGatesConcurrency`, `AZeroQueueLimitIsRefusedAndTheTaskStillRuns`, `NamedQueueLimitsAreIndependent`, `PriorityOrdersTasksAcrossNamedQueues`                                                                                                                                                                               |
| `Configuration/Source/Test/Queue.rs`       | `ATaskRanksItsPriorityIntoTheQueueLevel`, `StealTakesFromAPeerButNeverFromSelf`, `TheQueueCreatesOneContextPerWorker`                                                                                                                                                                                                                     |
| `Configuration/Source/Test/Scheduler.rs`   | `ASubmittedTaskRuns`, `HighPriorityRunsBeforeNormalAndLow`, `LowPriorityIsNotStarvedAfterAHighPriorityBurst`, `LocalLowBatchDoesNotDelayAHighInjectorTask`, `ManyWorkersStealEveryPriorityWithoutLosingTasks`, `APanickingTaskDoesNotKillItsWorker`, `AZeroWorkerCountFallsBackToAUsablePool`, `InWorkerIsTrueInsideATaskAndFalseOutside` |
| `Configuration/Source/Test/Stop.rs`        | `StopDrainsQueuedTasksBeforeWorkersExit`, `StopAbandonsAStuckWorkerAfterTheTimeout`, `StopIsIdempotent`                                                                                                                                                                                                                                   |

```bash
cargo test -p Echo
```

`cargo test -p Echo` runs the Cargo test targets (`Test/Assembly.rs`,
`Test/Boundary.rs`) and the `cfg(test)` suite under
`Configuration/Source/Test/`.

---

## Performance Model 📈

[`Echo`][Echo] 📣 ships no benchmark harness and no performance-proof harness;
the properties below are design properties, not measured numbers.

| Property          | Implementation                                                                                   |
| ----------------- | ------------------------------------------------------------------------------------------------ |
| Task creation     | One `Box::pin` per `Task::EchoTaskRow::Create`                                                   |
| Submission        | One injector push plus `Notify::notify_one`                                                      |
| Stealing          | `steal_batch_and_pop` from the injector, then a random-start walk over every peer, skipping self |
| Contention        | Lock-free `crossbeam-deque`; `Steal::Retry` loops the same attempt; no explicit backoff          |
| Idle behavior     | `Notify` wait with a 5 ms timeout                                                                |
| Shutdown bound    | 5 s per worker handle (`StopTimeout::Const`); stragglers are abandoned with a warning            |
| Worker model      | One Tokio task per worker, spawned with `tokio::spawn`; workers are not OS threads               |
| Named-queue limit | One `Semaphore` per named queue; a waiting task occupies its worker                              |
| Panic isolation   | `Guarded` future catches a panic at the poll boundary; the worker continues                      |

There is no scheduler metrics API. Observability is the
`land:echo:scheduler:start` telemetry event emitted by `Builder::Build` (a no-op
when the OTLP gate is closed) and log lines at `trace`, `info` and `warn` level
from the scheduler and workers.

---

## Usage Patterns 💡

### Custom Task Submission 📤

```rust
use Echo::Scheduler::Builder::SchedulerBuilder as SchedulerBuilder;
use Echo::Scheduler::Concurrency::SchedulerConcurrency as Concurrency;
use Echo::Task::Priority::TaskPriorityEnum as Priority;

let mut scheduler = SchedulerBuilder::Create()
    .WithWorkerCount(num_cpus::get())
    .WithQueue("index", Concurrency::Limit(2))
    .Build();

scheduler.Submit(async { update_ui().await }, Priority::High);
scheduler.Submit(async { process_data().await }, Priority::Normal);
scheduler.SubmitTo("index", async { cleanup_resources().await }, Priority::Low);

scheduler.Stop().await;
```

### Error Handling 🛡️

A task has `Output = ()`, so errors are handled inside the task:

```rust
scheduler.Submit(
    async {
        if let Err(error) = critical_operation().await {
            log::error!("critical operation failed: {error}");
        }
    },
    Priority::High,
);
```

A panic is caught by `Scheduler::Worker::Guarded`, warned about with the worker
index and panic payload, and does not terminate the worker. `Stop` never
propagates a join failure or panic; cancelled or panicked workers are warned
about and counted.

### Nested Work 🧭

When a task already runs on an [`Echo`][Echo] 📣 worker, submitting a child to the
same bounded pool can stall when every worker is a parent waiting on a child.
Check `Echo::Scheduler::InWorker::Fn()` and apply the child inline, as
[`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` does:

```rust
if Echo::Scheduler::InWorker::Fn() {
    // Apply inline; do not resubmit to the same bounded pool.
} else {
    scheduler.Submit(async move { /* ... */ }, Priority::Normal);
}
```

### Telemetry 📡

`Builder::Build` emits one `land:echo:scheduler:start` span per built pool with
the `worker_count` attribute. The event is a no-op when the OTLP gate is closed.
Span timestamps are Unix-epoch nanoseconds; the gate requires a debug build plus
`Capture` and `Emit`.

---

## Related Documentation 📚

- [Architecture.md][EchoArch] - the architecture overview
- [README.md][EchoReadme] - Element index, current shape and source map
- [Common][CommonArch] 🧑🏻‍🏭 - `Effect::Action`, `Effect::RunTime` and the shared
  telemetry surface
- [Mountain][MountainArch] ⛰️ - the `ApplicationRunTime` consumer
- [RustInfrastructure][LandRustInfrastructure] - `Rust` backend components
- [Building][LandBuilding] - build flow and [`Maintain`][Maintain] 💪🏻 commands

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Echo) |
[Report an Issue](https://github.com/CodeEditorLand/Echo/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[EchoArch]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[EchoReadme]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[LandRustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[LandBuilding]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
