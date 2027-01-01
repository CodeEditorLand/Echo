# [`Echo`][Echo] 📣: Work-Stealing Task Scheduler

[`Echo`][Echo] 📣 is a bounded work-stealing task scheduler for `Rust`. It is
the execution engine [`Mountain`][Mountain] ⛰️ uses for its async workloads:
tasks carry a `High`, `Normal` or `Low` priority, are submitted to one injector
per priority level, and are run by a pool of workers that each own local FIFO
deques and steal work when idle.

The crate root is `Configuration/Source/Library.rs`; the manifest is
`Cargo.toml`; the build script is `Configuration/Build.rs`.
[`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI; builds are
single-Variant through `Maintain Build --Variant <name>` or
`Maintain Build --Profile <name>`. [`Echo`][Echo] 📣 has no shell scripts of its
own.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Priority System](#priority-system)
4. [Work-Stealing Mechanism](#work-stealing-mechanism)
5. [Scheduler Configuration](#scheduler-configuration)
6. [Usage](#usage)
7. [Shutdown](#shutdown)
8. [Performance Characteristics](#performance-characteristics)
9. [Assembly and Boundary](#assembly-and-boundary)
10. [Shim Compatibility](#shim-compatibility)
11. [Related Documentation](#related-documentation)

---

```mermaid
graph TB
    subgraph Echo["Echo scheduler"]
        TASK["Task::EchoTaskRow<br/>boxed future + priority"]
        QUEUE["Queue::StealingQueue::QueueStealingQueue<br/>three injectors, three stealer lists, Notify"]
        SCHED["Scheduler::EchoScheduler<br/>worker handles + stop flag + named-queue semaphores"]
        WORKER["Scheduler::Worker::SchedulerWorker<br/>local High / Normal / Low FIFO deques"]
        TASK -->|"Rank()"| QUEUE
        QUEUE -->|"Context per worker"| WORKER
        SCHED -->|"owns"| QUEUE
        SCHED -->|"spawns via tokio::spawn"| WORKER
    end
    CALLER["Mountain ApplicationRunTime<br/>and other callers"] -->|"Submit / SubmitTo"| SCHED
```

## Overview 📋

[`Echo`][Echo] 📣 is a task scheduler that separates generic queueing from the
worker pool:

- `Queue` owns the priority-aware work-stealing queue and is generic over any
  type that states a rank.
- `Task` owns the schedulable unit: a boxed `Future<Output = ()>` plus a
  priority.
- `Scheduler` owns the worker pool, the builder API, named-queue limits, the
  stop flag and the in-worker marker.
- `Assembly` declares the Element's materials; `Boundary` delegates to
  `Common::Boundary`.

| Attribute    | Value                                                                                                                                   |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------- |
| Language     | `Rust` (edition 2024)                                                                                                                   |
| Crate type   | Library (`rlib`); no binary                                                                                                             |
| Crate root   | `Configuration/Source/Library.rs`                                                                                                       |
| Dependencies | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `crossbeam-deque`, `log`, `num_cpus`, `rand`, `tokio`                              |
| Consumed by  | [`Mountain`][Mountain] ⛰️                                                                                                               |
| Build        | `Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`; [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI |
| Build script | `Configuration/Build.rs` emits the package version and build identity through `Identity`                                                |

---

## Architecture 🏗️

[`Echo`][Echo] 📣 is organized into three core subsystems plus the Element
scaffolding:

```text
+------------------------------------------------------+
|                    Echo scheduler                     |
|                                                       |
|  +------------------------+  +----------------------+ |
|  |       Task layer       |  |   Scheduler layer    | |
|  |  - Task::EchoTaskRow        |  |  - Builder::SchedulerBuilder   | |
|  |  - Task::Priority      |  |  - Scheduler::EchoScheduler | |
|  |  - Task::Operation     |  |  - Worker::SchedulerWorker    | |
|  +------------------------+  +----------------------+ |
|                                                       |
|  +------------------------+  +----------------------+ |
|  |       Queue layer      |  |   Element scaffold   | |
|  |  - Prioritized::QueuePrioritized  |  |  - Assembly          | |
|  |  - Priority::QueuePriorityEnum      |  |  - Boundary          | |
|  |  - StealingQueue       |  |  - Test (cfg(test))  | |
|  +------------------------+  +----------------------+ |
+------------------------------------------------------+
```

### Module Map 🗺️

| Path                                                        | Purpose                                                                                              |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                           | Crate root; declares `Assembly`, `Boundary`, `Queue`, `Scheduler`, `Task` and the `cfg(test)` `Test` |
| `Configuration/Source/Task.rs`                              | `Task::EchoTaskRow { Operation, Priority }`                                                          |
| `Configuration/Source/Task/Priority.rs`                     | `Task::Priority::TaskPriorityEnum` (`High`, `Normal`, `Low`; ordered)                                |
| `Configuration/Source/Task/Operation.rs`                    | `Task::Operation::TaskOperationType = Pin<Box<dyn Future<Output = ()> + Send>>`                      |
| `Configuration/Source/Task/Create.rs`                       | `Task::EchoTaskRow::Create` boxes and pins a future                                                  |
| `Configuration/Source/Task/ImplPrioritized.rs`              | Maps `Task::Priority::TaskPriorityEnum` to `Queue::Priority::TaskPriorityEnum`                       |
| `Configuration/Source/Queue.rs`                             | Queue namespace router                                                                               |
| `Configuration/Source/Queue/Prioritized.rs`                 | `Prioritized::Trait { type Kind; fn Rank(&self) -> Self::Kind }`                                     |
| `Configuration/Source/Queue/Priority.rs`                    | `Queue::Priority::QueuePriorityEnum` (`High`, `Normal`, `Low`)                                       |
| `Configuration/Source/Queue/StealingQueue.rs`               | `StealingQueue::QueueStealingQueue<TTask>` handle over `Arc<Share::StealingQueueShare<TTask>>`       |
| `Configuration/Source/Queue/StealingQueue/Share.rs`         | Shared injectors, stealer lists and `Notify`                                                         |
| `Configuration/Source/Queue/StealingQueue/Context.rs`       | One worker's index, three local deques and the shared handle                                         |
| `Configuration/Source/Queue/StealingQueue/Create.rs`        | Builds the queue and one `Context` per worker                                                        |
| `Configuration/Source/Queue/StealingQueue/Submit.rs`        | Pushes a task to the injector its `Rank` names and wakes one idle worker                             |
| `Configuration/Source/Queue/StealingQueue/Wake.rs`          | Wakes every idle worker and leaves one permit for a late waiter                                      |
| `Configuration/Source/Queue/StealingQueue/Context/Steal.rs` | Tries the injector, then every peer from a random start, skipping self                               |
| `Configuration/Source/Scheduler.rs`                         | `Scheduler::EchoScheduler` pool state                                                                |
| `Configuration/Source/Scheduler/Builder.rs`                 | `Scheduler::Builder::SchedulerBuilder`                                                               |
| `Configuration/Source/Scheduler/Builder/Build.rs`           | Emits `land:echo:scheduler:start` and starts the pool                                                |
| `Configuration/Source/Scheduler/Builder/Create.rs`          | Default builder: logical CPU count, at least two                                                     |
| `Configuration/Source/Scheduler/Builder/Default.rs`         | Inherent `Default` constructor delegating to `Create`                                                |
| `Configuration/Source/Scheduler/Builder/WithWorkerCount.rs` | Sets the worker count; zero falls back to the CPU count, at least two                                |
| `Configuration/Source/Scheduler/Builder/WithQueue.rs`       | Records a named-queue limit; `Limit(0)` is refused                                                   |
| `Configuration/Source/Scheduler/Methods.rs`                 | Router for the pool's inherent methods                                                               |
| `Configuration/Source/Scheduler/Methods/Create.rs`          | Creates the pool and spawns one Tokio task per worker                                                |
| `Configuration/Source/Scheduler/Methods/Submit.rs`          | Wraps a future in a `Task::EchoTaskRow` and submits it                                               |
| `Configuration/Source/Scheduler/Methods/SubmitTo.rs`        | Submits to a named queue, gated by that queue's semaphore                                            |
| `Configuration/Source/Scheduler/Methods/Stop.rs`            | Idempotent shutdown bounded by `StopTimeout::Const`                                                  |
| `Configuration/Source/Scheduler/Concurrency.rs`             | `Concurrency::SchedulerConcurrency { Limit(usize), Unlimited }`                                      |
| `Configuration/Source/Scheduler/Drop.rs`                    | Signals workers when the pool is dropped without `Stop`                                              |
| `Configuration/Source/Scheduler/InWorker.rs`                | `InWorker::Fn() -> bool`, true inside an [`Echo`][Echo] 📣 worker task                                 |
| `Configuration/Source/Scheduler/RunInside.rs`               | Runs a future with the worker marker set                                                             |
| `Configuration/Source/Scheduler/StopTimeout.rs`             | `StopTimeout::Const = 5 s`                                                                           |
| `Configuration/Source/Scheduler/Worker.rs`                  | `Worker::SchedulerWorker` loop state                                                                 |
| `Configuration/Source/Scheduler/Worker/Create.rs`           | Binds a worker to its context and the stop flag                                                      |
| `Configuration/Source/Scheduler/Worker/Run.rs`              | Worker loop; drains on stop; waits up to 5 ms when idle                                              |
| `Configuration/Source/Scheduler/Worker/NextTask.rs`         | Highest-priority task first; local deque before stealing at each level                               |
| `Configuration/Source/Scheduler/Worker/StealLevel.rs`       | Delegates one level's steal to the worker context                                                    |
| `Configuration/Source/Scheduler/Worker/Execute.rs`          | Executes one task and isolates a panic                                                               |
| `Configuration/Source/Scheduler/Worker/Guarded.rs`          | Panic-isolating future wrapper                                                                       |
| `Configuration/Source/Assembly.rs`                          | Composite assembly declaration                                                                       |
| `Configuration/Source/Boundary.rs`                          | Product-plane boundary gate delegating to `Common::Boundary`                                         |
| `Configuration/Source/Boundary/Constants.rs`                | Views of the forbidden dependency and token tables                                                   |
| `Configuration/Source/Boundary/Check.rs`                    | Hard gate refusing as `echo_boundary refused: <detail>`                                              |
| `Configuration/Source/Boundary/Report.rs`                   | Tree scan with the silent-null scan enabled                                                          |
| `Configuration/Source/Boundary/Scan.rs`                     | Delegates `Scan_Text`, `Deps_Of` and `Facades_Of`                                                    |
| `Configuration/Source/Boundary/Summary.rs`                  | Report summary type alias                                                                            |
| `Configuration/Source/Test/`                                | `cfg(test)` tests for named queues, queue, scheduler and stop                                        |

---

## Priority System 📊

Tasks are classified into three closed priority tiers.
`Task::Priority::TaskPriorityEnum` is ordered (`PartialOrd`/`Ord`), and
`Queue::Prioritized::QueuePrioritized` lets the queue read a rank without
comparing task values.

| Priority   | Use case                                              | Placement                                                                   |
| ---------- | ----------------------------------------------------- | --------------------------------------------------------------------------- |
| **High**   | User interactions, UI updates, command execution      | Submitted to the `High` injector; each worker owns a `High` local deque     |
| **Normal** | File operations, configuration, extension API calls   | Submitted to the `Normal` injector; each worker owns a `Normal` local deque |
| **Low**    | Background indexing, search, telemetry, cache warming | Submitted to the `Low` injector; each worker owns a `Low` local deque       |

```rust
pub enum Enum {
    High,
    Normal,
    Low,
}
```

Each worker owns three local FIFO deques (High, Normal, Low) and checks them in
that order. Within a level the local deque is tried before stealing, so a worker
holding a lower-priority local batch cannot delay a higher-priority task sitting
in an injector or a peer deque. The order is fixed in
`Configuration/Source/Scheduler/Worker/NextTask.rs`:

1. local `High` pop, then steal `High`;
2. local `Normal` pop, then steal `Normal`;
3. local `Low` pop, then steal `Low`.

---

## Work-Stealing Mechanism 🔄

```mermaid
graph LR
    subgraph Pool["Echo scheduler"]
        HIGH["High injector"]
        NORMAL["Normal injector"]
        LOW["Low injector"]
        W1["Worker 1<br/>High / Normal / Low local deques"]
        W2["Worker 2<br/>High / Normal / Low local deques"]
        W3["Worker 3<br/>High / Normal / Low local deques"]
    end
    SUBMIT["Submit(task)"] --> HIGH
    SUBMIT --> NORMAL
    SUBMIT --> LOW
    HIGH --> W1
    HIGH --> W2
    NORMAL --> W2
    LOW --> W3
    W1 -.->|"steal from peers"| W2
    W2 -.->|"steal from peers"| W3
    W3 -.->|"steal from peers"| W1
```

[`Echo`][Echo] 📣 implements a work-stealing scheduler using `crossbeam-deque`'s
injector/stealer pattern. `Queue::StealingQueue::QueueStealingQueue<TTask>` is a
handle over `Arc<Share::StealingQueueShare<TTask>>`; the shared half holds one
injector and one stealer list per priority level plus a `tokio::sync::Notify`.

### Per-Worker Structure ⚙️

```text
Worker task (Context::StealingQueueContextRow<Task::EchoTaskRow>)
  +---> Identifier (usize)
  +---> Local: (Worker<Task>, Worker<Task>, Worker<Task>)
  |       +---> High FIFO deque
  |       +---> Normal FIFO deque
  |       +---> Low FIFO deque
  +---> Share: Arc<Share::StealingQueueShare<Task::EchoTaskRow>>
          +---> Injector: (Injector, Injector, Injector)   // High, Normal, Low
          +---> Stealer: (Vec<Stealer>, Vec<Stealer>, Vec<Stealer>)
          +---> Wake: tokio::sync::Notify
```

`crossbeam_deque::Worker` is not shareable: the local deques are owned by one
`Context`, which is moved into one worker and never cloned.

### Task Submission 📝

1. **External submission:** `Scheduler::EchoScheduler::Submit` wraps the future
   in `Task::EchoTaskRow::Create` and calls
   `StealingQueue::QueueStealingQueue::Submit`. The queue pushes the task to the
   injector its `Rank()` names and calls `Notify::notify_one()`.
2. **Internal submission:** a worker that spawns a subtask submits it the same
   way; the task enters the injector for its priority. A worker checks its own
   local deque before the injector and peers at each level.
3. **Work stealing:** when a worker's local deque for a level is empty, it tries
   the global injector with `steal_batch_and_pop`, then walks every peer once
   from a random start, skipping its own index. With one worker there is no peer
   to steal from.

### Stealing Strategy 🎯

| Aspect           | Implementation                                                                           |
| ---------------- | ---------------------------------------------------------------------------------------- |
| Victim selection | Random start over all peers; every peer is tried once; the worker's own index is skipped |
| Steal target     | `steal_batch_and_pop` moves a batch into the local deque and returns one task            |
| Lock-free        | `crossbeam-deque` atomic operations; no mutex                                            |
| Contention       | `Steal::Retry` loops the same attempt; there is no explicit backoff                      |
| Empty state      | After all three levels, the worker waits on `Share.Wake` for at most 5 ms                |
| Wake-up          | Submission calls `notify_one`; shutdown calls `notify_waiters` and leaves one permit     |

---

## Scheduler Configuration ⚙️

`Scheduler::Builder::SchedulerBuilder` is the fluent builder. `Create` and
`Default` produce a builder whose count is `num_cpus::get().max(2)`.

```rust
use Echo::Scheduler::Builder::SchedulerBuilder as SchedulerBuilder;
use Echo::Scheduler::Concurrency::SchedulerConcurrency as Concurrency;
use Echo::Task::Priority::TaskPriorityEnum as Priority;

let mut scheduler = SchedulerBuilder::Create()
    .WithWorkerCount(8)
    .WithQueue("index", Concurrency::Limit(2))
    .Build();

scheduler.Submit(async { handle_user_input().await }, Priority::High);
scheduler.Stop().await;
```

| Builder method           | Default                         | Description                                                                                                         |
| ------------------------ | ------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `Create()` / `Default()` | `num_cpus::get().max(2)`        | Builder with no named-queue limits                                                                                  |
| `WithWorkerCount(Count)` | Logical CPU count, at least two | Sets the worker count; `0` is refused and replaced by the CPU count, at least two                                   |
| `WithQueue(Name, Limit)` | No named queues                 | Records a named-queue limit; `Limit(0)` is refused and not recorded; an unknown name or `Unlimited` submits ungated |
| `Build()`                | -                               | Emits `land:echo:scheduler:start` with `worker_count`, then creates the pool                                        |

- `Scheduler::EchoScheduler::Create` is crate-private; `Build` is the only way
  to start a pool.
- `Build` panics outside a Tokio runtime because each worker is started with
  `tokio::spawn`.
- `Concurrency::SchedulerConcurrency` is `Limit(usize)` or `Unlimited`. Each
  named queue owns its own `Semaphore`; limits are independent, and a task
  waiting for a permit occupies its worker until one is released.
- Priority ordering is global across named queues: a `High` task from one named
  queue is drained before `Normal` or `Low` tasks from any other.
- Untagged `Submit` tasks are not subject to named-queue limits; only `SubmitTo`
  tasks are gated.

---

## Usage 💻

### Integration with [`Mountain`][Mountain] ⛰️ 🔗

[`Mountain`][Mountain] ⛰️ is the only Cargo consumer of [`Echo`][Echo] 📣. It
builds one pool and stores a shared `Arc<Echo::Scheduler::EchoScheduler>`;
[`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` submits effect work to that
pool at `Priority::Normal`, or applies the effect inline when
`Echo::Scheduler::InWorker::Fn()` is true.

```rust
use Echo::Scheduler::Builder::SchedulerBuilder as SchedulerBuilder;
use Echo::Task::Priority::TaskPriorityEnum as Priority;

// Create a pool with the default worker count.
let scheduler = SchedulerBuilder::Create().Build();

// Spawn with an explicit priority.
scheduler.Submit(async { handle_user_input().await }, Priority::High);

scheduler.Submit(
    async {
        read_file(path).await // Normal-priority work
    },
    Priority::Normal,
);

scheduler.Submit(
    async {
        index_workspace(workspace).await // Low-priority work
    },
    Priority::Low,
);
```

### Integration with [`Common`][Common] 🧑🏻‍🏭 🔗

[`Echo`][Echo] 📣 depends on [`Common`][Common] 🧑🏻‍🏭 for the boundary gate
(`Common::Boundary`) and for the start telemetry event
(`Common::Telemetry::Capture::Event::Fn`). It does not depend on
`Common::Effect` types: `Submit` and `SubmitTo` accept any
`Future<Output = ()> + Send + 'static`. [`Mountain`][Mountain] ⛰️ wraps an
effect in a task and applies it to the capability provider; [`Echo`][Echo] 📣
schedules the future.

### In-Worker Marker 🧭

`Echo::Scheduler::InWorker::Fn()` is true while the current task runs on an
[`Echo`][Echo] 📣 worker. [`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` checks
it and applies a nested effect inline instead of submitting it to the same
bounded pool, which avoids stalling when every worker is a parent waiting on a
child.

---

## Shutdown 🛑

`Scheduler::EchoScheduler::Stop` is idempotent and bounded:

1. It swaps the stop flag to `false`; a second call returns immediately.
2. It calls `Queue::Wake`, which notifies every idle worker so they observe the
   stop flag without waiting for the 5 ms poll timeout.
3. Workers finish queued tasks before exiting.
4. For each worker handle it waits at most `StopTimeout::Const` (5 s). A worker
   that does not stop in time is warned about by index, its handle is dropped,
   and shutdown continues with the remaining workers.
5. A cancelled or panicked worker is counted and warned about; `Stop` never
   propagates a join failure or panic.

Dropping the pool without `Stop` only flips the flag, warns and wakes the
workers; it does not await them. A task that never yields blocks its worker;
shutdown bounds the wait per worker but cannot pre-empt a stuck task.

---

## Performance Characteristics 📈

[`Echo`][Echo] 📣 ships no benchmark harness, so throughput and latency are
workload-dependent. The design properties below are the verifiable claims.

| Property           | Implementation                                                                                                                     |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------- |
| Task allocation    | One `Box::pin` per `Task::EchoTaskRow::Create`; `Task::Operation::TaskOperationType` is `Pin<Box<dyn Future<Output = ()> + Send>>` |
| Queue contention   | Lock-free `crossbeam-deque` injectors and local deques; no mutex                                                                   |
| Idle wake          | `Notify` with a 5 ms timeout; a submission wakes one idle worker                                                                   |
| Priority order     | `High`, then `Normal`, then `Low`; local deque before injector and peers at each level                                             |
| Work stealing      | Idle workers steal a batch from the injector, then from a random start over peers                                                  |
| Shutdown bound     | 5 s per worker handle (`StopTimeout::Const`); stragglers are abandoned with a warning                                              |
| Worker model       | One Tokio task per worker, spawned with `tokio::spawn`; workers are not OS threads                                                 |
| Named-queue limits | One `Semaphore` per named queue; a waiting task occupies its worker                                                                |

---

## Assembly and Boundary 🧭

`Configuration/Source/Assembly.rs` declares the [`Echo`][Echo] 📣 assembly:

| Material    | Division | Operation | Input → Output |
| ----------- | -------- | --------- | -------------- |
| `Task`      | Motion   | Enqueue   | job → task     |
| `Queue`     | Motion   | Schedule  | task → task    |
| `Scheduler` | Motion   | Invoke    | task → unit    |

The assembly requires `clock` and provides `scheduler`.

`Configuration/Source/Boundary.rs` delegates every rule to `Common::Boundary`:

- `Boundary::Check::Fn(EchoRoot)` is the hard gate and refuses as
  `echo_boundary refused: <detail>`.
- `Boundary::Report::Fn(EchoRoot)` scans the [`Echo`][Echo] 📣 tree with the
  silent-null scan enabled.
- `Configuration/Source/Boundary/Constants.rs` re-exports views of
  `Common::Boundary::FORBIDDEN_DEPS` and `Common::Boundary::FORBIDDEN_TOKENS`;
  [`Echo`][Echo] 📣 owns no second list.
- The gate scans text, not a Rust AST; line comments outside string and char
  literals are stripped.
- [`Echo`][Echo] 📣 has no generated tree; the gate does not read
  [Water][Water] 💧 ledgers.

`Configuration/Source/Test/` holds the `cfg(test)` suite; `Test/` holds the
Cargo integration targets declared in `Cargo.toml`:

| Test path                                  | Covers                                                                                        |
| ------------------------------------------ | --------------------------------------------------------------------------------------------- |
| `Test/Assembly.rs`                         | Assembly graph folds and validates (`Compositional::Element_Assembly_Test!(Echo, "Echo")`)    |
| `Test/Boundary.rs`                         | Product-plane boundary gate tests                                                             |
| `Configuration/Source/Test/NamedQueues.rs` | Named-queue limits, independent limits, zero-limit refusal and priority across named queues   |
| `Configuration/Source/Test/Queue.rs`       | Task rank, stealing from a peer but never self, one context per worker                        |
| `Configuration/Source/Test/Scheduler.rs`   | Priority order, low-priority starvation, panic isolation, zero-worker fallback and `InWorker` |
| `Configuration/Source/Test/Stop.rs`        | Drain before exit, abandoning a stuck worker after the timeout and idempotence                |

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level (🟠
> orange) and the application service level (🔵 blue). Gated behind `TierShim`
> env var (default: `None` - zero overhead). See the [Shim
> documentation][LandShim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📚

- [DeepDive.md][EchoDeep] - component-level details and test coverage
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
[LandShim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[EchoDeep]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/DeepDive.md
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
