<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Echo?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Echo?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Echo?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Echo?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Echo?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Echo?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

---

# [**Echo**][Echo] 📣

**Plane / Owner** - Product plane, owner [`Echo`][Echo] 📣: owns the
work-stealing queue, the scheduler pool and its tests; never reads
`Research/Keys`, driver crates or `Research/` artifacts; the boundary gate
delegates to `Common::Boundary` (`Test/Boundary.rs`).

The Resilient, High-Performance Task Scheduler for [`Land`][Land] 🏞️ 📣

> **`tokio::spawn` gives you fire-and-forget concurrency - no priority, no
> backpressure, no structured shutdown. A scheduler without priority awareness
> lets a background file-index stall a keystroke.**

_"Work is never stranded: idle workers steal a batch from a peer, high-priority
tasks run ahead of background work, queued work drains before shutdown, and a
worker that will not stop is abandoned after a five-second bound."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Echo/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Echo.svg)](https://crates.io/crates/Echo)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![Tokio Version](https://img.shields.io/badge/Tokio-v1-blue.svg)](https://tokio.rs/)
[![Crossbeam Version](https://img.shields.io/badge/Crossbeam-blueviolet.svg)](https://github.com/crossbeam-rs/crossbeam)

**[Rust API Documentation](https://rust.documentation.echo.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Plane and ownership](#plane-and-ownership)
9. [Getting Started](#getting-started)
10. [Security](#security)
11. [Compatibility](#compatibility)
12. [API Reference](#api-reference)
13. [Related Documentation](#related-documentation)
14. [License](#license)
15. [Changelog](#changelog)
16. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Echo**][Echo] 📣 is the bounded work-stealing task scheduler for `Rust`. It
decides which work runs when - and on which worker. [`Mountain`][Mountain] ⛰️,
the native `Rust`/`Tauri` backend, builds one pool and submits effect work to
it. [`Echo`][Echo] 📣 itself knows nothing about effects: `Submit` and
`SubmitTo` accept any `Future<Output = ()> + Send + 'static`.

The standard `tokio::spawn` is fine for network I/O, but it has no priority, no
named-queue backpressure and no structured shutdown. [`Echo`][Echo] 📣 adds
three mechanisms:

- **Priorities** - Tasks carry `High`, `Normal` or `Low`. Each priority has one
  global injector and one local FIFO deque per worker. Workers check `High`,
  then `Normal`, then `Low`; within a level they pop their local deque before
  stealing. A `High` task is therefore drained before `Normal` or `Low` work.
- **Work-stealing** - When a worker's local deque for a level is empty, it tries
  that level's injector, then walks every peer once from a random start,
  skipping itself. `steal_batch_and_pop` moves a batch into the local deque.
- **Structured shutdown** - `Stop` signals every worker, drains queued work and
  waits at most five seconds per worker handle. A worker that does not stop is
  warned about by index and its handle is dropped; cancelled or panicked workers
  are warned about, never propagated. `Stop` is idempotent, and `Drop` signals
  the workers when the pool was never stopped.

Callers keep latency-sensitive work ahead of background work by submitting at
`High` and indexing at `Low`. Nested work does not deadlock the pool because
[`Mountain`][Mountain] ⛰️ checks `Scheduler::InWorker::Fn()` and applies a child
effect inline instead of submitting it to the same bounded pool. A task that
panics does not take down its worker, and shutdown drains queued tasks within
the per-worker timeout.

[`Echo`][Echo] 📣 is three layers plus Element scaffolding. `Task` owns the
schedulable unit: a boxed future and its priority. `Queue` owns the generic
priority-aware work-stealing queue and is usable outside the scheduler.
`Scheduler` owns the worker pool, the builder API, named-queue semaphores and
the in-worker marker. `Assembly` and `Boundary` are the Element scaffolding.

---

## Key Features 📣

- **Work-Stealing Scheduler.**

    A priority-aware pool built on `crossbeam-deque`. Each worker owns three
    local FIFO deques (`High`, `Normal`, `Low`); the shared half holds three
    injectors, three stealer lists and a `tokio::sync::Notify`. At each level a
    worker pops its local deque first, then tries the injector, then peers from
    a random start, skipping itself.

- **Task Prioritization.**

    Every task carries a priority: `High`, `Normal` or `Low`. A task's rank
    names its injector and local deque; the queue never compares two tasks by
    value. Workers take the highest priority level first.

- **Fluent Builder API.**

    Configure a pool before it starts. `Create()` and `Default()` default to
    `num_cpus::get().max(2)` workers. `WithWorkerCount(0)` is refused and falls
    back to that default. `WithQueue(Name, Limit)` records a named-queue limit;
    `Limit(0)` is refused and not recorded.

- **Named-Queue Limits.**

    `Concurrency::SchedulerConcurrency` is `Limit(usize)` or `Unlimited`. Each
    named queue owns its own `Semaphore`; `SubmitTo` gates the task on that
    queue. Limits are independent, priority ordering is global across named
    queues, and untagged `Submit` tasks are not gated. A task waiting for a
    permit occupies its worker.

- **Bounded Graceful Shutdown.**

    `Stop` is idempotent and waits at most five seconds per worker handle.
    Queued tasks drain first; a straggler is abandoned with a warning. Cancelled
    or panicked workers are warned about and never propagated. Dropping the pool
    signals its workers but does not await them.

- **Lock-Free Queues.**

    Queue operations use `crossbeam-deque`'s lock-free injector, worker and
    stealer primitives. Submission pushes to the injector its `Rank()` names and
    calls `notify_one`. No mutex is involved.

- **Idle Wake.**

    An idle worker waits on a `Notify` signal with a five-millisecond timeout. A
    submission calls `notify_one`, so an idle worker starts the next task
    without waiting for the timeout. Shutdown calls `notify_waiters` and leaves
    one permit for a late waiter.

- **Decoupled Queue Library.**

    The work-stealing queue is generic over
    `Queue::Prioritized::QueuePrioritized` and usable outside the pool. One
    `Context` is built per worker and moved, never cloned, into that worker.

- **In-Worker Marker.**

    `Scheduler::InWorker::Fn()` is true while a task runs on an
    [`Echo`][Echo] 📣 worker. [`Mountain`][Mountain] ⛰️'s `ApplicationRunTime`
    uses this to apply a child effect inline instead of resubmitting it to the
    same bounded pool, which avoids stalling when every worker is a parent
    waiting on a child.

- **Panic Isolation.**

    `Worker::Execute` wraps each task in `Guarded::WorkerGuarded`. A panic is
    caught at the poll boundary, warned about with the worker index and payload,
    and the worker continues with the next task.

- **Start Telemetry.**

    `Builder::Build` emits one `land:echo:scheduler:start` event with the
    `worker_count` attribute. Emission is OTLP-only and development opt-in; the
    event is a no-op when the gate is closed. Span timestamps are Unix-epoch
    nanoseconds.

---

## Core Architecture Principles 🏗️

| Principle                  | Description                                                                                                                                                                                         | Key Components                                                                                                                             |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| **Work Stealing**          | Lock-free `crossbeam-deque` injectors and local FIFO deques; an idle worker tries the injector for a level, then peers from a random start, skipping itself.                                        | `Queue::StealingQueue::QueueStealingQueue`, `Queue::StealingQueue::Context::StealingQueueContextRow`, `Scheduler::Worker::SchedulerWorker` |
| **Priority Scheduling**    | Three closed priority tiers (`High`, `Normal`, `Low`) index three injectors and three local deques. `Queue::Prioritized::QueuePrioritized` decouples rank assignment from the queue implementation. | `Task::Priority::TaskPriorityEnum`, `Queue::Prioritized::QueuePrioritized`, `Queue::Priority::TaskPriorityEnum`                            |
| **Structured Concurrency** | A supervised pool with explicit startup (`Build`) and bounded shutdown (`Stop`, five seconds per worker, idempotent, `Drop` signals). The pool owns its queue and its handles together.             | `Scheduler::EchoScheduler`, `Scheduler::Builder::SchedulerBuilder`                                                                         |
| **Decoupling**             | The generic queue knows nothing about `Tokio` workers or [`Mountain`][Mountain] ⛰️; the scheduler owns the pool and the concrete task type.                                                         | `Queue::StealingQueue::QueueStealingQueue<TTask>`, `Task::EchoTaskRow`, `Scheduler::EchoScheduler`                                         |
| **Composability**          | `Submit` and `SubmitTo` accept any `Future<Output = ()> + Send + 'static`, making the pool easy to integrate with any asynchronous `Rust` codebase.                                                 | `Task::EchoTaskRow`, `Scheduler::EchoScheduler::Submit`                                                                                    |
| **Panic Isolation**        | A task panic is caught at the poll boundary, warned about and does not terminate its worker.                                                                                                        | `Scheduler::Worker::Guarded`                                                                                                               |
| **Explicit Refusal**       | A zero worker count, a fourth priority level, a shared local deque and a propagated join error are each refused, warned about or prevented by the type instead of guessed at.                       | `Scheduler::Builder::SchedulerBuilder`, `Scheduler::EchoScheduler`, `StealingQueue::Context::StealingQueueContextRow`                      |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef common   fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,stroke-dasharray:5 5,color:#0a3a0a;
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef echo     fill:#fffde0,stroke:#f0b429,stroke-width:2px,color:#4a3500;
    classDef worker   fill:#ffe0f0,stroke:#c0396a,stroke-width:1px,color:#4a0020;

    subgraph COMMON["Common 🧩 - Shared Foundation"]
        Telemetry["Telemetry::Capture::Event::Fn 📡 land:echo:scheduler:start"]:::common
        Boundary["Boundary 🛡️ delegated gate"]:::common
    end

    subgraph MOUNTAIN["Mountain ⛰️ - Application Logic"]
        RunTime["ApplicationRunTime ⏱️ submits effects at Priority::Normal"]:::mountain
        Env["Environment/ Providers 🔧 concrete service impls"]:::mountain
    end

    subgraph ECHO["Echo 📣 - Work-Stealing Scheduler"]
        direction TB
        subgraph SCHEDULER["Scheduler/"]
            Builder["Builder.rs ⚙️ Create, WithWorkerCount, WithQueue, Build"]:::echo
            Concurrency["Concurrency.rs 📐 Limit / Unlimited"]:::echo
            Core["Scheduler.rs 🎛️ Submit, SubmitTo, Stop, Drop"]:::echo
            Worker["Worker.rs 🏃 Tokio task per worker, steal-on-idle"]:::worker
            Builder --> Core
            Builder -.->|"records"| Concurrency
            Core --> Worker
        end
        subgraph QUEUE["Queue/"]
            StealQ["StealingQueue.rs 🔒 handle over one Arc"]:::echo
            Share["StealingQueue/Share.rs 📣 three injectors, three stealer lists, Notify"]:::echo
            Context["StealingQueue/Context.rs 🧵 three local FIFO deques"]:::echo
            Prioritized["Prioritized.rs 🏷️ Trait::Rank"]:::echo
            StealQ --- Share
            Share --- Context
        end
        subgraph TASK["Task/"]
            TaskDef["Task.rs + Priority.rs + Operation.rs + Create.rs 📦 boxed future + rank"]:::echo
        end

        Worker -->|"local pop, then steal"| Context
        Context -->|"injector, then peers"| StealQ
        Core -->|"enqueues by Rank"| StealQ
        TaskDef -.->|"implements"| Prioritized
    end

    RunTime -->|"Submit(Future, Priority::TaskPriorityEnum)"| Core
    Builder -->|"emits"| Telemetry
    Worker -->|"executes using"| Env
    RunTime -.->|"checks InWorker before Submit"| Core
```

**Connection paths:**

| Path                                          | Protocol / Mechanism                         | Use Case                                                                                                                           |
| --------------------------------------------- | -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ → [`Echo`][Echo] 📣 | `Submit(Future, Priority::TaskPriorityEnum)` | Dispatch effect work to the pool at `Priority::Normal`; `ApplicationRunTime` applies a nested effect inline when `InWorker` is set |
| Worker → Local Deque                          | `crossbeam-deque::Worker` FIFO               | Each worker pops its own `High`, `Normal`, `Low` deque first at each level                                                         |
| Worker → Injector                             | `crossbeam-deque::Injector` steal            | A worker whose local deque for a level is empty calls `steal_batch_and_pop` on that level's injector                               |
| Worker → Peer Worker                          | `crossbeam-deque::Stealer` steal             | Workers walk every peer once from a random start, skipping themselves                                                              |
| Worker → `Share::Wake`                        | `tokio::sync::Notify`                        | Idle workers wait up to five milliseconds; a submission calls `notify_one`; `Stop` calls `notify_waiters` and leaves one permit    |
| Anything → [`Echo`][Echo] 📣                  | `Submit` / `SubmitTo`                        | Any caller can submit any `Future<Output = ()> + Send + 'static`; `SubmitTo` gates on a named-queue semaphore                      |
| [`Echo`][Echo] 📣 → [`Common`][Common] 🧑🏻‍🏭     | `Common::Telemetry::Capture::Event::Fn`      | One `land:echo:scheduler:start` event per built pool, with `worker_count`; OTLP-only and development opt-in                        |

---

## Key Components 🧩

| Component         | Path                                                  | Description                                                                                                                                            |
| ----------------- | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Library Entry     | `Configuration/Source/Library.rs`                     | Crate root (`rlib`): declares `Assembly`, `Boundary`, `Queue`, `Scheduler`, `Task` and the `#[cfg(test)]` `Test` module                                |
| Assembly          | `Configuration/Source/Assembly.rs`                    | `Compositional::Element_Assembly!`: materials `Task`, `Queue`, `Scheduler`; requires `clock`, provides `scheduler`                                     |
| Boundary          | `Configuration/Source/Boundary.rs`                    | Product-plane boundary gate delegating to `Common::Boundary`; `Boundary/` holds `Check`, `Constants`, `Report`, `Scan` and `Summary`                   |
| Scheduler         | `Configuration/Source/Scheduler.rs`                   | `Scheduler::EchoScheduler`: owns `Queue`, `WorkerHandles`, `IsRunning` and `QueueLimits`; methods live under `Scheduler/Methods/`                      |
| Scheduler Builder | `Configuration/Source/Scheduler/Builder.rs`           | `Scheduler::Builder::SchedulerBuilder`: `Create`, `Default`, `WithWorkerCount`, `WithQueue`, `Build` (emits start telemetry)                           |
| Concurrency       | `Configuration/Source/Scheduler/Concurrency.rs`       | `Scheduler::Concurrency::SchedulerConcurrency`: `Limit(usize)` or `Unlimited`, the per-name queue answer                                               |
| Scheduler Methods | `Configuration/Source/Scheduler/Methods.rs`           | `Create` (spawns one `Tokio` task per worker), `Submit`, `SubmitTo`, `Stop`                                                                            |
| Worker            | `Configuration/Source/Scheduler/Worker.rs`            | `Scheduler::Worker::SchedulerWorker`: `Create`, `Run`, `NextTask`, `StealLevel`, `Execute`, `Guarded`                                                  |
| Worker Loop       | `Configuration/Source/Scheduler/Worker/Run.rs`        | Drains queued work, waits up to 5 ms on `Share.Wake`, exits when stopped and empty                                                                     |
| Stop Timeout      | `Configuration/Source/Scheduler/StopTimeout.rs`       | `StopTimeout::Const`: five-second per-worker shutdown bound                                                                                            |
| In-Worker Marker  | `Configuration/Source/Scheduler/InWorker.rs`          | `InWorker::Fn()`: reads the `tokio::task_local!` marker set by `RunInside::Fn`                                                                         |
| Drop              | `Configuration/Source/Scheduler/Drop.rs`              | Signals workers when the pool is dropped without `Stop`; does not await them                                                                           |
| Queue             | `Configuration/Source/Queue.rs`                       | Module index for `Prioritized`, `Priority` and `StealingQueue`                                                                                         |
| Prioritized       | `Configuration/Source/Queue/Prioritized.rs`           | `Queue::Prioritized::Trait`: associated `Kind` and `Rank(&self) -> Kind`                                                                               |
| Queue Priority    | `Configuration/Source/Queue/Priority.rs`              | `Queue::Priority::QueuePriorityEnum`: the three levels (`High`, `Normal`, `Low`)                                                                       |
| StealingQueue     | `Configuration/Source/Queue/StealingQueue.rs`         | `Queue::StealingQueue::QueueStealingQueue<TTask>`: handle over `Arc<Share>`; `Create` returns the handle plus one context per worker; `Submit`, `Wake` |
| Context           | `Configuration/Source/Queue/StealingQueue/Context.rs` | `StealingQueue::Context::StealingQueueContextRow`: worker index, three local FIFO deques, shared half; moved, never cloned                             |
| Share             | `Configuration/Source/Queue/StealingQueue/Share.rs`   | `StealingQueue::Share::StealingQueueShare`: three injectors, three stealer lists, `Wake: Notify`                                                       |
| Task              | `Configuration/Source/Task.rs`                        | `Task::EchoTaskRow`: `Operation` + `Priority`; implements `Prioritized::QueuePrioritized` through `Task/ImplPrioritized.rs`                            |
| Task Create       | `Configuration/Source/Task/Create.rs`                 | `Task::EchoTaskRow::Create`: boxes and pins a `Send + 'static` future                                                                                  |
| Operation         | `Configuration/Source/Task/Operation.rs`              | `Task::Operation::TaskOperationType`: `Pin<Box<dyn Future<Output = ()> + Send>>`                                                                       |
| Task Priority     | `Configuration/Source/Task/Priority.rs`               | `Task::Priority::TaskPriorityEnum`: `High`, `Normal`, `Low`, ordered                                                                                   |
| Tests             | `Configuration/Source/Test/`                          | `cfg(test)` tests for named queues, queue, scheduler and stop; `Configuration/Source/Test.rs` is the module index                                      |
| Build Script      | `Configuration/Build.rs`                              | Emits the package version and build identity directives through `Identity::Emit::Standard::Fn`                                                         |
| Element Card      | `Source/Template.rs`                                  | The Element index card: emoji `📣` plus repository link                                                                                                |
| Assembly Test     | `Test/Assembly.rs`                                    | `Compositional::Element_Assembly_Test!(Echo, "Echo")` - the assembly graph must fold and validate                                                      |
| Boundary Test     | `Test/Boundary.rs`                                    | `Common::Boundary_Tests!(Echo)` - product-plane boundary gate tests                                                                                    |

---

## Project Structure 🗺️

```text
Element/Echo/
├── Configuration/
│   ├── Build.rs                    # Emit package version and build identity through Identity
│   └── Source/                     # Echo crate root (rlib), path = Configuration/Source/Library.rs
│       ├── Library.rs              # Module index: Assembly, Boundary, Queue, Scheduler, Task, Test
│       ├── Assembly.rs             # Composite::Material::Assembly::MaterialAssembly: Task, Queue, Scheduler
│       ├── Boundary.rs             # Product-plane boundary gate delegating to Common::Boundary
│       ├── Boundary/
│       │   ├── Check.rs            # Hard gate refusing as echo_boundary refused: <detail>
│       │   ├── Constants/          # Views of the forbidden dependency and token tables
│       │   ├── Report.rs           # Tree scan with the silent-null scan enabled
│       │   ├── Scan/               # Scan_Text, Deps_Of, Facades_Of
│       │   └── Summary.rs          # Report summary type alias
│       ├── Scheduler.rs            # Scheduler::EchoScheduler: Queue, WorkerHandles, IsRunning, QueueLimits
│       ├── Scheduler/
│       │   ├── Builder.rs          # Scheduler::Builder::SchedulerBuilder: fluent configuration
│       │   ├── Builder/
│       │   │   ├── Build.rs        # Emits land:echo:scheduler:start and creates the pool
│       │   │   ├── Create.rs       # Default builder: logical CPU count, at least two
│       │   │   ├── Default.rs      # Inherent Default constructor delegating to Create
│       │   │   ├── WithQueue.rs    # Records a named-queue limit; Limit(0) is refused
│       │   │   └── WithWorkerCount.rs # Sets the worker count; zero falls back to the default
│       │   ├── Concurrency.rs      # Scheduler::Concurrency::SchedulerConcurrency: Limit / Unlimited
│       │   ├── Drop.rs             # Signals workers when dropped without Stop
│       │   ├── InWorker.rs         # InWorker::Fn(): task-local worker check
│       │   ├── Methods.rs          # Router for the pool's inherent methods
│       │   ├── Methods/
│       │   │   ├── Create.rs       # Creates the pool and spawns one Tokio task per worker
│       │   │   ├── Stop.rs         # Bounded idempotent shutdown
│       │   │   ├── Submit.rs       # Wraps a future and submits it
│       │   │   └── SubmitTo.rs     # Submits to a named queue with a semaphore gate
│       │   ├── RunInside.rs        # Sets the worker marker for a future
│       │   ├── StopTimeout.rs      # Five-second per-worker shutdown bound
│       │   └── Worker.rs           # Scheduler::Worker::SchedulerWorker: loop state
│       │       ├── Create.rs       # Binds a worker to its context and stop flag
│       │       ├── Execute.rs      # Runs a task and isolates panics
│       │       ├── Guarded.rs      # Panic-isolating future wrapper
│       │       ├── Guarded/
│       │       │   └── ImplFuture.rs # Guarded Future implementation
│       │       ├── NextTask.rs     # Priority order and local-before-steal
│       │       ├── Run.rs          # Worker loop and idle wait
│       │       └── StealLevel.rs   # Per-level steal delegation
│       ├── Queue.rs                # Module index: Prioritized, Priority, StealingQueue
│       ├── Queue/
│       │   ├── Prioritized.rs      # Queue::Prioritized::QueuePrioritized: Kind + Rank
│       │   ├── Priority.rs         # Queue::Priority::QueuePriorityEnum: High / Normal / Low
│       │   ├── StealingQueue.rs    # Queue::StealingQueue::QueueStealingQueue: handle over Arc<Share>
│       │   └── StealingQueue/
│       │       ├── Context.rs      # StealingQueue::Context::StealingQueueContextRow: per-worker deques
│       │       ├── Context/
│       │       │   └── Steal.rs    # Injector-then-peer steal
│       │       ├── Create.rs       # Builds the queue and one context per worker
│       │       ├── Share.rs        # Injectors, stealers, Notify
│       │       ├── Submit.rs       # Enqueue by rank and wake one idle worker
│       │       └── Wake.rs         # Wake every idle worker on shutdown
│       ├── Task.rs                 # Task::EchoTaskRow: Operation + Priority
│       ├── Task/
│       │   ├── Create.rs           # Boxes and pins a future
│       │   ├── ImplPrioritized.rs  # Maps task priority to queue priority
│       │   ├── Operation.rs        # Task::Operation::TaskOperationType: boxed pinned future
│       │   └── Priority.rs         # Task::Priority::TaskPriorityEnum: High / Normal / Low
│       ├── Test.rs                 # cfg(test) module index
│       └── Test/                   # NamedQueues, Queue, Scheduler, Stop and Support modules
├── Source/
│   └── Template.rs                 # Element index card (emoji + repository link)
├── Test/
│   ├── Assembly.rs                 # Element assembly declaration test
│   └── Boundary.rs                 # Product-plane boundary gate tests
├── Documentation/
│   └── GitHub/
│       ├── README.md               # Current shape, source map and boundaries
│       ├── Architecture.md         # Architecture overview
│       └── DeepDive.md             # Component-level details
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

[**Echo**][Echo] 📣 is the task scheduler of the [**Land**][Land] 🏞️ Code
Editor. [`Mountain`][Mountain] ⛰️, the native `Rust`/`Tauri` backend, builds one
pool and holds a shared `Arc<Echo::Scheduler::EchoScheduler>`. Its
`ApplicationRunTime`
(`Element/Mountain/Configuration/Source/RunTime/Execute/Run.rs`) submits effect
work to the pool at `Priority::Normal` and awaits a oneshot reply; when
`Echo::Scheduler::InWorker::Fn()` is true it applies the effect inline instead
of submitting it to the same bounded pool. [`Mountain`][Mountain] ⛰️ wraps
effects; [`Echo`][Echo] 📣 schedules futures and does not depend on
`Common::Effect` types.

[`Echo`][Echo] 📣 sits alongside [**Common**][Common] 🧑🏻‍🏭 (shared abstract
foundation, boundary gate and telemetry capture), [**Rest**][Rest] ⛱️ (bundler
and server pipeline), [**Cocoon**][Cocoon] 🦋 (extension host) and
[**Air**][Air] 🪁 (background daemon). [`Mountain`][Mountain] ⛰️ is
[`Echo`][Echo] 📣's only Cargo consumer; any other caller holding a scheduler
handle can submit through `Submit` or `SubmitTo`.

### Integration 🔗

| Consumer                    | How [`Echo`][Echo] 📣 is Used                                                                                                                                                                                                                        |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Builds one pool, holds `Arc<Echo::Scheduler::EchoScheduler>`, submits effect work via `Submit(Future, Priority::TaskPriorityEnum)` at `Normal`, and checks `Echo::Scheduler::InWorker::Fn()` to apply a child effect inline instead of re-submitting |
| [**Common**][Common] 🧑🏻‍🏭     | Supplies the boundary gate (`Common::Boundary`) and `Common::Telemetry::Capture::Event::Fn`, which `Builder::Build` calls for `land:echo:scheduler:start`; [`Echo`][Echo] 📣 does not depend on `Common::Effect` types                               |
| **Any `Tokio` runtime**     | [`Echo`][Echo] 📣 spawns its workers with `tokio::spawn`, so it runs inside any `Tokio`-based `Rust` application without its own runtime; `Build` panics outside a `Tokio` runtime                                                                   |
| [**Maintain**][Maintain] 💪🏻 | Owns the build, update and format CLI and collects `Source/Template.rs` through `Grammar::Template!` to write the Element index card                                                                                                                 |

---

## Plane and ownership 🧭

- **Plane:** Product plane.
- **Owner:** [`Echo`][Echo] 📣.
- **Writes:** The [`Echo`][Echo] 📣 library, its tests and its Element card.
- **Gates:** `cargo test -p Echo` and the Element boundary gate
  (`Test/Boundary.rs`).
- **Boundary:** `Configuration/Source/Boundary.rs` delegates to
  `Common::Boundary`; [`Echo`][Echo] 📣 owns no second forbidden-token or
  forbidden-dependency list.
- **No shell scripts:** [`Maintain`][Maintain] 💪🏻 owns the build, update and
  format CLI; [`Echo`][Echo] 📣 has no `.sh` scripts of its own.

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- A `Tokio` runtime with the time driver enabled ([`Echo`][Echo] 📣 uses
  `tokio::spawn` and `tokio::time::timeout`)

### Build 📦

[`Maintain`][Maintain] 💪🏻 owns the build CLI; builds are single-Variant through
`Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`. The
crate also builds directly with Cargo:

```bash
cd Element/Echo
cargo build -p Echo
```

### Test 🧪

```bash
# Run the cfg(test) unit tests and the Cargo test targets
cargo test -p Echo

# Run the Element assembly declaration test
cargo test -p Echo --test Assembly

# Run the Element boundary gate tests
cargo test -p Echo --test Boundary

# Run with logging
RUST_LOG=debug cargo test
```

### Usage 🚀

Create the scheduler when the application initializes. The builder defaults to
`num_cpus::get().max(2)` workers so work-stealing is always viable:

```rust
use std::sync::Arc;
use Echo::Scheduler::Builder::SchedulerBuilder as SchedulerBuilder;
use Echo::Task::Priority::TaskPriorityEnum as Priority;

let scheduler = Arc::new(SchedulerBuilder::Create().WithWorkerCount(8).Build());
```

Submit asynchronous tasks from anywhere. Tasks are queued by priority and run by
the next free worker:

```rust
scheduler.Submit(
    async {
        println!("This is running on an Echo worker task!");
        // ... perform some work ...
    },
    Priority::Normal,
);

// High-priority work jumps ahead of background tasks
scheduler.Submit(async { /* critical work */ }, Priority::High);
```

Gate work on a named queue with a concurrency limit:

```rust
use Echo::Scheduler::Concurrency::SchedulerConcurrency as Concurrency;

let scheduler = Arc::new(
    SchedulerBuilder::Create()
        .WithWorkerCount(8)
        .WithQueue("index", Concurrency::Limit(2))
        .Build(),
);

scheduler.SubmitTo("index", async { /* index one file */ }, Priority::Low);
```

Inside a task that is already on a worker, check the marker before submitting a
child effect to the same pool:

```rust
use Echo::Scheduler;

if Scheduler::InWorker::Fn() {
    // Already on an Echo worker: apply the child effect inline instead of
    // submitting it to the same bounded pool.
}
```

Shut down before the application exits. `Stop` is idempotent, waits at most five
seconds per worker, warns about a straggler and drops its handle, and never
propagates a join error. It drains queued tasks within that bound:

```rust
// Note: Arc::try_unwrap requires the Arc to have only one strong reference.
if let Ok(mut scheduler) = Arc::try_unwrap(scheduler) {
    scheduler.Stop().await;
}
```

Dropping the pool without calling `Stop` signals the workers but does not await
them.

### Key Dependencies 🧩

| Crate                 | Purpose                                                                                                                              |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `tokio`               | Async runtime powering worker tasks; `Notify` for idle wake, `Semaphore` for named-queue limits and `timeout` for the shutdown bound |
| `crossbeam-deque`     | Lock-free `Injector`, [`Worker`][Worker] 🍩 and `Stealer` primitives for the three priority levels                                   |
| `bbtree`              | Ordered `BBTreeMap` tables for the scheduler's queues and tasks                                                                      |
| `rand`                | Random start over peers when a worker steals                                                                                         |
| `num_cpus`            | Default worker count (`num_cpus::get().max(2)`)                                                                                      |
| `log`                 | Structured logging for scheduler and worker lifecycle, including straggler and join-error warnings                                   |
| [`Common`][Common] 🧑🏻‍🏭 | Boundary gate and `Telemetry::Capture::Event::Fn` for the scheduler start event                                                      |
| `Compositional`       | `Element_Assembly!` for `Configuration/Source/Assembly.rs` and `Element_Assembly_Test!` for `Test/Assembly.rs`                       |
| `Identity`            | Build-script directives for `Configuration/Build.rs`                                                                                 |
| `Composite`           | The `Composite::Material::Assembly::MaterialAssembly` model the assembly declaration folds into                                      |

### Telemetry 📡

`Builder::Build` emits one `land:echo:scheduler:start` event per built pool with
the `worker_count` attribute. Emission is OTLP-only and development opt-in: the
event is a no-op when the gate is closed, and the gate requires a debug build
plus `Capture` and `Emit`. Span timestamps are Unix-epoch nanoseconds.
[`Echo`][Echo] 📣 exposes no scheduler metrics API; throughput and latency are
workload-dependent, and the documented properties are design properties.

---

## Security 🔒

As a pure library crate, [`Echo`][Echo] 📣 provides architectural guarantees
rather than runtime enforcement:

| Layer                   | Mechanism                                                                                                                                                                                    |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Safe Rust**           | No `unsafe` code - every queue, worker and shutdown path goes through safe `Rust` abstractions                                                                                               |
| **Bounded shutdown**    | `Stop` waits at most `StopTimeout::Const` (five seconds) per worker, warns about a straggler and drops its handle; cancelled or panicked workers are warned about, never propagated          |
| **Idempotent stop**     | A second `Stop` logs and returns; `Drop` signals the workers if `Stop` was never called, so workers are told to stop even without an explicit shutdown call                                  |
| **Bounded concurrency** | Worker count is configurable and `WithWorkerCount(0)` is refused and replaced by `num_cpus::get().max(2)`, so a pool always has at least two workers; named-queue limits cap `SubmitTo` work |
| **Panic isolation**     | `Guarded::WorkerGuarded` catches a task panic at the poll boundary, warns about it and keeps the worker alive                                                                                |
| **Decoupled design**    | The `Queue` module is generic and independent; a task cannot name a deque that disagrees with its priority                                                                                   |
| **Bounded drain**       | Workers finish queued tasks before exiting, within the per-worker stop timeout.                                                                                                              |

---

## Compatibility 🔌

[`Echo`][Echo] 📣 is designed to be compatible with:

| Target                      | Integration                                                                                                                                                                                      |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️ | Only Cargo consumer - builds one pool, holds `Arc<Echo::Scheduler::EchoScheduler>`, submits effect work at `Normal` and checks `Scheduler::InWorker::Fn()` before applying a child effect inline |
| [**Common**][Common] 🧑🏻‍🏭     | Boundary gate and `Telemetry::Capture::Event::Fn`; [`Echo`][Echo] 📣 does not depend on `Common::Effect` types                                                                                   |
| **Any `Tokio` runtime**     | [`Echo`][Echo] 📣 spawns workers with `tokio::spawn` and integrates with any `Tokio`-based `Rust` application; `Build` requires a `Tokio` runtime                                                |
| **Generic queue users**     | `Queue::StealingQueue::QueueStealingQueue<TTask>` is generic over `Prioritized::QueuePrioritized` and usable outside the scheduler                                                               |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.echo.editor.land/)** 📖
- [Architecture](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md) -
  work-stealing mechanism, priority system and configuration
- [Deep Dive](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/DeepDive.md) -
  component-level details and test coverage
- [Element README](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/README.md) -
  current shape, source map and boundaries

---

## Related Documentation 📖

- [Deep Dive](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth technical details of the work-stealing algorithm
- [Architecture](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md) -
  architecture overview
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Echo/tree/Current/CHANGELOG.md) -
  version history
- [**Mountain**][Mountain] ⛰️ - primary consumer, native `Tauri` desktop shell -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Common**][Common] 🧑🏻‍🏭 - shared abstract foundation and telemetry -
  [GitHub](https://github.com/CodeEditorLand/Common)
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components
- [Building](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md) -
  build flow and [`Maintain`][Maintain] 💪🏻 commands
- [Architecture Overview](https://Editor.Land/Doc/architecture) - Land system
  architecture
- [Why Rust](https://Editor.Land/Doc/why-rust)
- [Contribution Guide](https://github.com/CodeEditorLand/Echo/tree/Current/CONTRIBUTING.md)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the [`LICENSE`](https://github.com/CodeEditorLand/Echo/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Echo/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Echo) |
[Report an Issue](https://github.com/CodeEditorLand/Echo/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
