# [`Echo`][Echo] 📣 - Work-Stealing Task Scheduler Element

[`Echo`][Echo] 📣 is the bounded work-stealing task scheduler for
[`Land`][Land] 🏞️. It provides three priority tiers (`High`, `Normal`, `Low`),
per-priority injectors, per-worker local FIFO deques, named-queue concurrency
limits and a bounded, idempotent shutdown. [`Mountain`][Mountain] ⛰️'s
`ApplicationRunTime` is its consumer.

Refer to [Architecture.md][EchoArch] for the architecture overview and
[DeepDive.md][EchoDeep] for component-level details.

---

## Table of Contents 📑

1. [Current shape](#current-shape)
2. [Source map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current shape 📋

- **Task layer.** `Configuration/Source/Task.rs` declares
  `Task::EchoTaskRow { Operation, Priority }`.
  `Task::Operation::TaskOperationType` is
  `Pin<Box<dyn Future<Output = ()> + Send>>`; `Task::EchoTaskRow::Create` boxes
  and pins a `Send + 'static` future. `Task::Priority::TaskPriorityEnum` is the
  closed, ordered set `High`, `Normal`, `Low`.
- **Queue layer.** `Configuration/Source/Queue.rs` is generic over
  `Queue::Prioritized::QueuePrioritized`.
  `StealingQueue::QueueStealingQueue<TTask>` is a handle over
  `Arc<Share::StealingQueueShare<TTask>>`; the shared half holds three
  injectors, three stealer lists and a `Notify`, and each worker's `Context`
  holds three local FIFO deques. Submission pushes to the injector its `Rank()`
  names and wakes one idle worker; stealing tries the injector first, then peers
  from a random start, skipping self.
- **Scheduler layer.** `Configuration/Source/Scheduler.rs` owns the pool:
  `Queue`, `WorkerHandles`, `IsRunning` and `QueueLimits`. The builder defaults
  to `num_cpus::get().max(2)` workers; a zero worker count falls back to that
  default. `Submit` wraps a future in a task; `SubmitTo` gates a task on a named
  queue's semaphore. Workers are Tokio tasks spawned with `tokio::spawn`, not OS
  threads.
- **Priority order.** Each worker checks `High`, then `Normal`, then `Low`,
  trying its local deque before the injector and peers at each level. A
  low-priority local batch cannot delay a high-priority injector task, and a
  high-priority burst does not starve low-priority work.
- **Named-queue limits.** `Concurrency::SchedulerConcurrency` is `Limit(usize)`
  or `Unlimited`. Each named queue owns its own `Semaphore`; limits are
  independent, priority ordering is global across named queues, and untagged
  `Submit` tasks are not gated. `Limit(0)` is refused.
- **Shutdown.** `Stop(&mut self)` is idempotent, wakes idle workers, drains
  queued work and waits at most `StopTimeout::Const` (5 s) per worker handle. A
  straggler is warned about and abandoned; cancelled or panicked workers are
  warned about and never propagated. Dropping the pool without `Stop` signals
  the workers but does not await them.
- **In-worker marker.** `Scheduler::InWorker::Fn()` is true while a task runs on
  an [`Echo`][Echo] 📣 worker. [`Mountain`][Mountain] ⛰️'s `ApplicationRunTime`
  applies a nested effect inline when the marker is set instead of submitting it
  to the same bounded pool.
- **Telemetry.** `Builder::Build` emits one `land:echo:scheduler:start` span per
  built pool with the `worker_count` attribute. Emission is OTLP-only and
  development opt-in; the event is a no-op when the gate is closed. Span
  timestamps are Unix-epoch nanoseconds.
- **Assembly and boundary.** `Configuration/Source/Assembly.rs` declares the
  `Task`, `Queue` and `Scheduler` materials, requires `clock` and provides
  `scheduler`. `Configuration/Source/Boundary.rs` delegates the product-plane
  boundary gate to `Common::Boundary`.
- **Build.** [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI.
  Builds are single-Variant through `Maintain Build --Variant <name>` or
  `Maintain Build --Profile <name>`. [`Echo`][Echo] 📣 has no shell scripts of
  its own; `Configuration/Build.rs` emits the package version and build identity
  through `Identity`.
- **Tests.** The `cfg(test)` suite lives under `Configuration/Source/Test/`;
  `Test/Assembly.rs` and `Test/Boundary.rs` are the Cargo integration targets
  declared in `Cargo.toml`.

---

## Source map 🗺️

| Path                                                        | Role                                                                                               |
| ----------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                           | Crate root: `Assembly`, `Boundary`, `Queue`, `Scheduler`, `Task` and the `cfg(test)` `Test` module |
| `Configuration/Source/Task.rs`                              | `Task::EchoTaskRow` and module declarations                                                        |
| `Configuration/Source/Task/Priority.rs`                     | `Task::Priority::TaskPriorityEnum` (`High`, `Normal`, `Low`)                                       |
| `Configuration/Source/Task/Operation.rs`                    | `Task::Operation::TaskOperationType` boxed future alias                                            |
| `Configuration/Source/Task/Create.rs`                       | `Task::EchoTaskRow::Create` boxes and pins a future                                                |
| `Configuration/Source/Task/ImplPrioritized.rs`              | Maps task priority to queue priority                                                               |
| `Configuration/Source/Queue.rs`                             | Queue namespace router                                                                             |
| `Configuration/Source/Queue/Prioritized.rs`                 | `Prioritized::QueuePrioritized` rank seam                                                          |
| `Configuration/Source/Queue/Priority.rs`                    | `Queue::Priority::QueuePriorityEnum`                                                               |
| `Configuration/Source/Queue/StealingQueue.rs`               | `StealingQueue::QueueStealingQueue<TTask>` handle                                                  |
| `Configuration/Source/Queue/StealingQueue/Share.rs`         | Shared injectors, stealers and `Notify`                                                            |
| `Configuration/Source/Queue/StealingQueue/Context.rs`       | Per-worker local deques and shared handle                                                          |
| `Configuration/Source/Queue/StealingQueue/Create.rs`        | Builds the queue and one context per worker                                                        |
| `Configuration/Source/Queue/StealingQueue/Submit.rs`        | Enqueue by rank and wake one idle worker                                                           |
| `Configuration/Source/Queue/StealingQueue/Wake.rs`          | Wake every idle worker on shutdown                                                                 |
| `Configuration/Source/Queue/StealingQueue/Context/Steal.rs` | Injector-then-peer steal                                                                           |
| `Configuration/Source/Scheduler.rs`                         | `Scheduler::EchoScheduler` pool state                                                              |
| `Configuration/Source/Scheduler/Builder.rs`                 | `Scheduler::Builder::SchedulerBuilder`                                                             |
| `Configuration/Source/Scheduler/Builder/Build.rs`           | Emits the start event and creates the pool                                                         |
| `Configuration/Source/Scheduler/Builder/Create.rs`          | Default builder                                                                                    |
| `Configuration/Source/Scheduler/Builder/Default.rs`         | Inherent `Default` constructor                                                                     |
| `Configuration/Source/Scheduler/Builder/WithWorkerCount.rs` | Worker-count setter                                                                                |
| `Configuration/Source/Scheduler/Builder/WithQueue.rs`       | Named-queue limit recorder                                                                         |
| `Configuration/Source/Scheduler/Methods.rs`                 | Inherent-method router                                                                             |
| `Configuration/Source/Scheduler/Methods/Create.rs`          | Spawns one Tokio task per worker                                                                   |
| `Configuration/Source/Scheduler/Methods/Submit.rs`          | Wraps a future and submits it                                                                      |
| `Configuration/Source/Scheduler/Methods/SubmitTo.rs`        | Submits to a named queue with a semaphore gate                                                     |
| `Configuration/Source/Scheduler/Methods/Stop.rs`            | Bounded idempotent shutdown                                                                        |
| `Configuration/Source/Scheduler/Concurrency.rs`             | `Limit(usize)` / `Unlimited`                                                                       |
| `Configuration/Source/Scheduler/Drop.rs`                    | Signals workers when dropped without `Stop`                                                        |
| `Configuration/Source/Scheduler/InWorker.rs`                | `InWorker::Fn()` task-local check                                                                  |
| `Configuration/Source/Scheduler/RunInside.rs`               | Sets the worker marker for a future                                                                |
| `Configuration/Source/Scheduler/StopTimeout.rs`             | Five-second per-worker shutdown bound                                                              |
| `Configuration/Source/Scheduler/Worker.rs`                  | `Worker::SchedulerWorker` loop state                                                               |
| `Configuration/Source/Scheduler/Worker/Create.rs`           | Binds a worker to its context and stop flag                                                        |
| `Configuration/Source/Scheduler/Worker/Run.rs`              | Worker loop and idle wait                                                                          |
| `Configuration/Source/Scheduler/Worker/NextTask.rs`         | Priority order and local-before-steal                                                              |
| `Configuration/Source/Scheduler/Worker/StealLevel.rs`       | Per-level steal delegation                                                                         |
| `Configuration/Source/Scheduler/Worker/Execute.rs`          | Runs a task and isolates panics                                                                    |
| `Configuration/Source/Scheduler/Worker/Guarded.rs`          | Panic-isolating future wrapper                                                                     |
| `Configuration/Source/Assembly.rs`                          | Composite assembly declaration                                                                     |
| `Configuration/Source/Boundary.rs`                          | Product-plane boundary gate delegating to `Common::Boundary`                                       |
| `Configuration/Source/Boundary/Constants.rs`                | Views of the forbidden dependency and token tables                                                 |
| `Configuration/Source/Boundary/Check.rs`                    | Hard gate                                                                                          |
| `Configuration/Source/Boundary/Report.rs`                   | Tree scan with the silent-null scan enabled                                                        |
| `Configuration/Source/Boundary/Scan.rs`                     | Delegated scan helpers                                                                             |
| `Configuration/Source/Boundary/Summary.rs`                  | Report summary type alias                                                                          |
| `Configuration/Source/Test/`                                | `cfg(test)` tests for named queues, queue, scheduler and stop                                      |
| `Test/Assembly.rs`                                          | Assembly declaration test                                                                          |
| `Test/Boundary.rs`                                          | Boundary gate tests                                                                                |
| `Configuration/Build.rs`                                    | Build script: package version and build identity                                                   |
| `Cargo.toml`                                                | Crate manifest and test target declarations                                                        |

---

## Boundaries 🛡️

- **Land context.** [`Land`][Land] 🏞️ comprises 17 Elements: [`Air`][Air] 🪁,
  [`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
  [`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
  [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
  [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌,
  [`Vine`][Vine] 🌿, [`Water`][Water] 💧, [`Wind`][Wind] 🍃 and
  [`Worker`][Worker] 🍩. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree. There
  is no Output Element.
- **Consumers.** [`Mountain`][Mountain] ⛰️ is the only Cargo consumer of
  [`Echo`][Echo] 📣. It holds a shared `Arc<Echo::Scheduler::EchoScheduler>` and
  submits effect work at `Priority::Normal`, or applies the effect inline when
  `Echo::Scheduler::InWorker::Fn()` is true.
- **[`Common`][Common] 🧑🏻‍🏭 dependency.** [`Echo`][Echo] 📣 depends on
  [`Common`][Common] 🧑🏻‍🏭 for the boundary gate and the start telemetry event; it
  does not depend on `Common::Effect` types. `Submit` and `SubmitTo` accept any
  `Future<Output = ()> + Send + 'static`.
- **Generic queue.** `Queue::StealingQueue::QueueStealingQueue` is generic over
  `Prioritized::QueuePrioritized` and can be used outside the scheduler. The
  local deques are owned by one worker context and are never shared.
- **No shell scripts.** [`Maintain`][Maintain] 💪🏻 owns the build, update and
  format CLI; builds are single-Variant through
  `Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`.
  `Configuration/Build.rs` emits the package version and build identity.
- **No metrics API or benchmark harness.** Observability is the
  `land:echo:scheduler:start` event and scheduler/worker log lines. Throughput
  and latency are workload-dependent; the documented properties are design
  properties.
- **Boundary gate.** The gate delegates to `Common::Boundary`, scans the
  [`Echo`][Echo] 📣 tree with the silent-null scan enabled, and owns no second
  forbidden-token or forbidden-dependency list. [`Echo`][Echo] 📣 has no
  generated tree.

---

## Related Documentation 📚

- [Architecture.md][EchoArch] - architecture overview
- [DeepDive.md][EchoDeep] - component-level details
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
[EchoDeep]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/DeepDive.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[LandRustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[LandBuilding]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
