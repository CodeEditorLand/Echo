# **Echo**

**Plane / Owner** - Product plane, owner `Echo`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Echo?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Echo" target="_blank">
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
			<a href="https://GitHub.Com/CodeEditorLand/Echo" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Echo/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

The Resilient, High-Performance Task Scheduler for `Land` 📣

> **`tokio::spawn` gives you fire-and-forget concurrency - no priority, no
> backpressure, no structured shutdown. CPU-bound work blocks the executor,
> starving latency-sensitive tasks. A task scheduler without priority awareness
> means a background file-index can stall a keystroke.**

_"Every CPU core stays busy. High-priority tasks always pre-empt background
work. Queued work drains before shutdown, and a worker that will not stop is
abandoned after a five-second bound."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Echo/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Echo.svg)](https://crates.io/crates/Echo)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.95.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![Tokio Version](https://img.shields.io/badge/Tokio-v1-blue.svg)](https://tokio.rs/)
[![Crossbeam Version](https://img.shields.io/badge/Crossbeam-blueviolet.svg)](https://github.com/crossbeam-rs/crossbeam)

**[Rust API Documentation](https://rust.documentation.echo.editor.land/)** 📖

---

## Overview 📋

**Echo** is a task scheduler for `Rust` that decides which work runs when - and
on which CPU core. It is the execution engine `Mountain` ⛰️ uses to run
everything from processing keystrokes to indexing files in the background.

The standard `tokio::spawn` is fine for network I/O, but CPU-heavy work -
parsing, diffing, indexing - can block the executor and stall everything else.
Echo solves this with three mechanisms:

- **Priorities** - Tasks carry `High`, `Normal` or `Low`. UI responses and
  keystroke processing run at `High` and always jump ahead of background work
  like file indexing or syntax analysis.
- **Work-stealing** - If one worker is busy and another is idle, the idle one
  pulls a batch from the busy one's queue. No core sits idle while work is
  waiting.
- **Structured shutdown** - Stopping the scheduler signals every worker and
  waits at most five seconds per worker handle. A worker that does not stop is
  warned about by index and its handle is dropped; join errors are warned about,
  never propagated. `Stop` is idempotent, and dropping the pool signals the
  workers when the pool was never stopped. Queued work drains within that bound.

Echo keeps the editor responsive while background work continues. Typing and UI
updates stay ahead of file indexing and analysis. Nested work does not deadlock
the pool, and a task that panics does not take down its worker. Shutdown drains
queued tasks within the per-worker timeout.

Echo is two layers. A generic `Queue` module owns the work-stealing logic, and
any project can use it. A `Scheduler` layer on top owns priority ordering and
worker management. It also owns the builder API and the in-worker marker. That
marker keeps nested submissions from deadlocking the pool.

---

## Key Features 📣

- **Work-Stealing Scheduler.**

    A priority-aware work-stealing pool built on `crossbeam-deque`. Each worker
    owns local queues for `High`, `Normal` and `Low` work. Idle workers check
    the shared queue first, then take waiting tasks from a random peer.

- **Task Prioritization.**

    Every task carries a priority: `High`, `Normal` or `Low`. A task's rank
    names its queue; the queue never compares two tasks by value. Workers take
    the highest priority work first.

- **Fluent Builder API.**

    Configure a pool before it starts. The builder sets the worker count and
    optional named-queue limits. It defaults to one worker per CPU, with a
    minimum of two, and refuses a zero count.

- **Bounded Graceful Shutdown.**

    Stopping the pool is idempotent and waits at most five seconds per worker.
    Queued tasks drain first; a straggler is abandoned with a warning. Cancelled
    or panicked workers are warned about and never propagated. Dropping the pool
    signals its workers.

- **Lock-Free Performance.**

    Queue operations use `crossbeam-deque`'s lock-free primitives. Submission
    goes to the shared queue for the task's priority. Each worker pops locally,
    steals a batch when idle and falls back to the shared queue last. No mutex
    is involved.

- **Idle Wake, Not Polling.**

    An idle worker waits on a `Notify` signal with a five-millisecond timeout.
    The next submission wakes it, so idle workers no longer wake every
    millisecond.

- **Decoupled Queue Library.**

    The work-stealing queue is generic and usable outside the pool. One context
    is built per worker and moved, never cloned, into that worker.

- **In-Worker Marker.**

    A task can tell when it already runs on an Echo worker. The backend uses
    this to await child work inline instead of resubmitting it, which would
    deadlock when every worker waits on a child.

- **Start Telemetry.**

    Building a pool emits one `land:echo:scheduler:start` event with its worker
    count. The Boot dashboard can track worker-pool size across processes that
    link Echo. The event is a no-op when capture is off.

---

## Core Architecture Principles 🏗️

| Principle                  | Description                                                                                                                                                                             | Key Components                                                                      |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| **Work Stealing**          | Lock-free `crossbeam-deque` structures with random victim selection keep every core productive. Idle workers pull from the global injector and then from a peer's local deques.         | `Queue::StealingQueue::Struct`, `Scheduler::Worker::Struct`                         |
| **Priority Scheduling**    | Three closed priority tiers (`High`, `Normal`, `Low`) index three deques. `Queue::Prioritized::Trait` decouples rank assignment from the queue implementation.                          | `Task::Priority::Enum`, `Queue::Prioritized::Trait`                                 |
| **Structured Concurrency** | A supervised pool with explicit startup (`Build`) and bounded shutdown (`Stop`, five seconds per worker, idempotent, `Drop` signals). The pool owns its queue and its handles together. | `Scheduler::Struct`, `Scheduler::Builder::Struct`                                   |
| **Decoupling**             | The generic queue knows nothing about `Tokio` workers or `Mountain` ⛰️; the scheduler owns the pool and the concrete task type.                                                         | `Queue::StealingQueue::Struct<TTask>`, `Task::Struct`, `Scheduler::Struct`          |
| **Composability**          | `Submit` accepts any `Future<Output = ()> + Send + 'static`, making the pool easy to integrate with any asynchronous `Rust` codebase.                                                   | `Task::Struct`, `Scheduler::Struct::Submit`                                         |
| **Explicit Refusal**       | A zero worker count, a fourth priority level, a shared local deque and a propagated join error are each refused or warned about by name instead of guessed at.                          | `Scheduler::Builder::Struct`, `Scheduler::Struct`, `StealingQueue::Context::Struct` |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef common   fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,stroke-dasharray:5 5,color:#0a3a0a;
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef echo     fill:#fffde0,stroke:#f0b429,stroke-width:2px,color:#4a3500;
    classDef worker   fill:#ffe0f0,stroke:#c0396a,stroke-width:1px,color:#4a0020;

    subgraph COMMON["Common 🧩 - Shared Foundation"]
        Telemetry["Telemetry::Capture::Event 📡 land:echo:scheduler:start"]:::common
    end

    subgraph MOUNTAIN["Mountain ⛰️ - Application Logic"]
        RunTime["RunTime/Execute/Run.rs ⏱️ ActionEffect executor"]:::mountain
        Env["Environment/ Providers 🔧 concrete service impls"]:::mountain
    end

    subgraph ECHO["Echo 📣 - Work-Stealing Scheduler"]
        direction TB
        subgraph SCHEDULER["Scheduler/"]
            Builder["Builder.rs ⚙️ fluent config, defaults to num_cpus"]:::echo
            Concurrency["Concurrency.rs 📐 Limit / Unlimited"]:::echo
            Core["Scheduler.rs 🎛️ Submit, Stop, InWorker"]:::echo
            Workers["Worker.rs 🏃 Tokio task per worker, steal-on-idle"]:::worker
            Builder --> Core
            Builder -.records.-> Concurrency
            Core --> Workers
        end
        subgraph QUEUE["Queue/"]
            StealQ["StealingQueue.rs 🔒 crossbeam-deque, lock-free"]:::echo
            Share["StealingQueue/Share.rs 📣 injectors, stealers, Notify"]:::echo
            Context["StealingQueue/Context.rs 🧵 per-worker deques"]:::echo
            Prioritized["Prioritized.rs 🏷️ Trait::Rank"]:::echo
            StealQ --- Share
            Share --- Context
        end
        subgraph TASK["Task/"]
            TaskDef["Task.rs + Priority.rs + Operation.rs 📦 future + rank"]:::echo
        end

        Workers -- steals from --> StealQ
        Core -- enqueues --> StealQ
        TaskDef -.implements.-> Prioritized
    end

    RunTime -- creates Future from ActionEffect --> Core
    Builder -- emits --> Telemetry
    Workers -- executes using --> Env
    RunTime -. checks InWorker before Submit .-> Core
```

**Connection paths:**

| Path                    | Protocol / Mechanism             | Use Case                                                                         |
| ----------------------- | -------------------------------- | -------------------------------------------------------------------------------- |
| `Mountain` ⛰️ → Echo 📣 | `Submit(Future, Priority::Enum)` | Dispatch `ActionEffect`-derived futures to the worker pool at `Normal` priority  |
| Worker → Peer Worker    | `crossbeam-deque` steal          | Idle workers pull a batch from a peer's local deques, skipping themselves        |
| Worker → Injector Queue | `crossbeam-deque` steal          | Workers fall back to the global injector when local and peer deques are empty    |
| Worker → `Share::Wake`  | `tokio::sync::Notify`            | Idle workers sleep until a submission wakes one, with a five-millisecond timeout |
| Anything → Echo         | `Submit(Future, Priority::Enum)` | Any caller can submit any `Future<Output = ()> + Send + 'static`                 |
| Echo → Common           | `Telemetry::Capture::Event::Fn`  | One `land:echo:scheduler:start` event per built pool, with `worker_count`        |

---

## Key Components 🧩

| Component         | Path                                                  | Description                                                                                                                     |
| ----------------- | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry     | `Configuration/Source/Library.rs`                     | Crate root (`rlib`): declares `Assembly`, `Boundary`, `Queue`, `Scheduler`, `Task` and the `#[cfg(test)]` test module           |
| Assembly          | `Configuration/Source/Assembly.rs`                    | `Composite::Material::Assembly::Struct`: materials `Task`, `Queue`, `Scheduler`; requires `clock`, provides `scheduler`                           |
| Scheduler         | `Configuration/Source/Scheduler.rs`                   | `Scheduler::Struct`: `Submit`, `SubmitTo`, `Stop` (five-second per-worker bound, idempotent), `Drop`, `InWorker()`, `RunInside` |
| Scheduler Builder | `Configuration/Source/Scheduler/Builder.rs`           | `Scheduler::Builder::Struct`: `Create`, `WithWorkerCount`, `WithQueue`, `Build` (emits start telemetry)                         |
| Concurrency       | `Configuration/Source/Scheduler/Concurrency.rs`       | `Scheduler::Concurrency::Enum`: `Limit(usize)` or `Unlimited`, the per-name queue answer                                        |
| Worker            | `Configuration/Source/Scheduler/Worker.rs`            | `Scheduler::Worker::Struct`: local pop, batch steal, `Share::Wake` wait with five-millisecond timeout                           |
| Queue             | `Configuration/Source/Queue.rs`                       | Module index for `Prioritized`, `Priority` and `StealingQueue`                                                                  |
| Prioritized       | `Configuration/Source/Queue/Prioritized.rs`           | `Queue::Prioritized::Trait`: associated `Kind` and `Rank(&self) -> Kind`                                                        |
| Queue Priority    | `Configuration/Source/Queue/Priority.rs`              | `Queue::Priority::Enum`: the three deques (`High`, `Normal`, `Low`)                                                             |
| StealingQueue     | `Configuration/Source/Queue/StealingQueue.rs`         | `Queue::StealingQueue::Struct<TTask>`: `Create(Count)` returns the handle plus one context per worker; `Submit`                 |
| Context           | `Configuration/Source/Queue/StealingQueue/Context.rs` | `StealingQueue::Context::Struct`: worker index, three local deques, shared half; moved, never cloned                            |
| Share             | `Configuration/Source/Queue/StealingQueue/Share.rs`   | `StealingQueue::Share::Struct`: three injectors, three stealer sets, `Wake: Notify`                                             |
| Task              | `Configuration/Source/Task.rs`                        | `Task::Struct`: `Operation` + `Priority`; implements `Prioritized::Trait`                                                       |
| Operation         | `Configuration/Source/Task/Operation.rs`              | `Task::Operation::Type`: `Pin<Box<dyn Future<Output = ()> + Send>>`                                                             |
| Task Priority     | `Configuration/Source/Task/Priority.rs`               | `Task::Priority::Enum`: `High`, `Normal`, `Low`, ordered                                                                        |
| Tests             | `Configuration/Source/Test.rs`                        | Unit tests: rank maps to deque, highest priority first, submitted task runs, zero count yields a pool, `Stop` is idempotent     |
| Build Script      | `Configuration/Build.rs`                              | Emits the package version and build identity directives through `Identity::Emit::Standard::Fn`                                    |
| Element Card      | `Source/Template.rs`                                  | The `Land/Element/README.md` index card: emoji `📣` plus repository link                                                        |
| Assembly Test     | `Test/Assembly.rs`                                    | `Compositional::Element_Assembly_Test!(Echo, "Echo")` - the assembly graph must fold and validate                               |

---

## Project Structure 🗺️

```text
Element/Echo/
├── Configuration/
│   ├── Build.rs                    # Bake CARGO_PKG_VERSION from Cargo.toml
│   └── Source/                     # Echo crate root (rlib), path = Configuration/Source/Library.rs
│       ├── Library.rs              # Module index: Assembly, Boundary, Queue, Scheduler, Task, Test
│       ├── Assembly.rs             # Composite::Material::Assembly::Struct: Task, Queue, Scheduler
│       ├── Boundary.rs             # Product-plane boundary gate
│       ├── Scheduler.rs            # Scheduler::Struct: Submit, SubmitTo, Stop, Drop, InWorker, RunInside
│       ├── Scheduler/
│       │   ├── Builder.rs          # Scheduler::Builder::Struct: fluent configuration
│       │   ├── Concurrency.rs      # Scheduler::Concurrency::Enum: Limit / Unlimited
│       │   └── Worker.rs           # Scheduler::Worker::Struct: steal loop, Notify wait
│       ├── Queue.rs                # Module index: Prioritized, Priority, StealingQueue
│       ├── Queue/
│       │   ├── Prioritized.rs      # Queue::Prioritized::Trait: Kind + Rank
│       │   ├── Priority.rs         # Queue::Priority::Enum: High / Normal / Low deques
│       │   ├── StealingQueue.rs    # Queue::StealingQueue::Struct: Create + Submit
│       │   └── StealingQueue/
│       │       ├── Context.rs      # StealingQueue::Context::Struct: per-worker deques
│       │       └── Share.rs        # StealingQueue::Share::Struct: injectors, stealers, Wake
│       ├── Task.rs                 # Task::Struct: Operation + Priority
│       ├── Task/
│       │   ├── Operation.rs        # Task::Operation::Type: boxed pinned future
│       │   └── Priority.rs         # Task::Priority::Enum: High / Normal / Low
│       └── Test.rs                 # Unit tests for the queue and scheduler
├── Source/
│   └── Template.rs                 # Element index card (emoji + repository link)
├── Test/
│   ├── Assembly.rs                 # Element assembly declaration test
│   └── Boundary.rs                 # Product-plane boundary gate tests
├── Documentation/
│   └── GitHub/
│       ├── Architecture.md         # Internal module structure and data flow
│       └── DeepDive.md             # In-depth technical details
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

**Echo** is the execution engine of the **Land** Code Editor. `Mountain` ⛰️, the
native `Rust`/`Tauri` backend, submits `ActionEffect`-derived futures to the
scheduler and awaits a oneshot reply; Echo distributes that work across its
workers by priority while the `Environment` provider implementations supply the
concrete capabilities. High-priority UI operations - keystroke processing,
command execution, diagnostics - pre-empt background work like file indexing and
syntax analysis.

Echo sits alongside **Common** 🧩 (shared abstract foundation and telemetry
capture), **Rest** 🌊 (bundler and server pipeline), **Cocoon** 🦋 (extension
host) and **Air** 🪁 (background daemon). It is the only Element that owns a
worker pool; every other Element either submits to it or runs on the caller's
`Tokio` runtime.

### Integration 🔗

| Consumer                | How Echo is Used                                                                                                                                                                                                  |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️         | `RunTime/Execute/Run.rs` submits an `Action::Struct` at `Task::Priority::Enum::Normal` and awaits the oneshot reply; checks `Echo::Scheduler::InWorker::Fn()` and runs a child effect inline instead of re-submitting |
| **Common** 🧩           | Supplies shared types and `Common::Telemetry::Capture::Event::Fn`, which `Builder::Struct::Build` calls for `land:echo:scheduler:start`; `ActionEffect` is a Common/Mountain pattern, not an Echo type            |
| **Any `Tokio` runtime** | Echo spawns its workers with `tokio::spawn`, so it runs inside any `Tokio`-based `Rust` application without its own runtime                                                                                       |
| **Maintain** 📚         | Collects `Source/Template.rs` through `Grammar::Template!` to write the Element index card                                                                                                                        |

---

## Plane and ownership 🧭

- **Plane:** Product plane.
- **Owner:** Echo.
- **Writes:** The Echo library, its tests and its Element card.
- **Gates:** `cargo test -p Echo` and the Element boundary gate.

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.95.0 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- A `Tokio` runtime with the time driver enabled (Echo uses `tokio::spawn` and
  `tokio::time::timeout`)

### Build 📦

```bash
cd Element/Echo
cargo build -p Echo
```

### Test 🧪

```bash
# Run the unit tests (Configuration/Source/Test.rs)
cargo test -p Echo

# Run the Element assembly declaration test
cargo test -p Echo --test Assembly

# Run with logging
RUST_LOG=debug cargo test
```

### Usage 🚀

Create the scheduler when the application initializes. The builder defaults to
`num_cpus::get().max(2)` workers so work-stealing is always viable:

```rust
use std::sync::Arc;
use Echo::{Scheduler::Builder, Task::Priority};

let Scheduler = Arc::new(Builder::Struct::Create().WithWorkerCount(8).Build());
```

Submit asynchronous tasks from anywhere. Tasks are queued by priority and run by
the next free worker:

```rust
Scheduler.Submit(
    async {
        println!("This is running on an Echo worker thread!");
        // ... perform some work ...
    },
    Priority::Enum::Normal,
);

// High-priority work jumps ahead of background tasks
Scheduler.Submit(async { /* critical work */ }, Priority::Enum::High);
```

Inside a task that is already on a worker, check the marker before submitting a
child effect to the same pool:

```rust
use Echo::Scheduler;

if Scheduler::InWorker::Fn() {
    // Already on a worker: await the child inline instead of submitting it.
}
```

Shut down before the application exits. `Stop` is idempotent, waits at most five
seconds per worker, warns about a straggler and drops its handle, and never
propagates a join error. It drains queued tasks within that bound:

```rust
// Note: Arc::try_unwrap requires the Arc to have only one strong reference.
if let Ok(mut Scheduler) = Arc::try_unwrap(Scheduler) {
    Scheduler.Stop().await;
}
```

### Key Dependencies 🧩

| Crate             | Purpose                                                                                                        |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| `tokio`           | Async runtime powering worker tasks; `Notify` for idle wake and `timeout` for the shutdown bound               |
| `crossbeam-deque` | Lock-free `Injector`, `Worker` and `Stealer` primitives for the three priority levels                          |
| `rand`            | Random victim selection when a worker steals from a peer                                                       |
| `num_cpus`        | Default worker count (`num_cpus::get().max(2)`)                                                                |
| `log`             | Structured logging for scheduler and worker lifecycle, including straggler and join-error warnings             |
| `Common` 🧩       | Shared workspace types and `Telemetry::Capture::Event::Fn` for the scheduler start event                       |
| `Compositional`   | `Element_Assembly!` for `Configuration/Source/Assembly.rs` and `Element_Assembly_Test!` for `Test/Assembly.rs` |
| `Identity`        | Build-script directives for `Configuration/Build.rs`                                                           |
| `Composite`       | The `Composite::Material::Assembly::Struct` model the assembly declaration folds into                                            |

---

## Security 🔒

As a pure library crate, Echo provides architectural guarantees rather than
runtime enforcement:

| Layer                   | Mechanism                                                                                                                                                  |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Safe Rust**           | No `unsafe` code - every queue, worker and shutdown path goes through safe `Rust` abstractions                                                             |
| **Bounded shutdown**    | `Stop` waits at most `StopTimeout` (five seconds) per worker, warns about a straggler and drops its handle; join errors are warned about, never propagated |
| **Idempotent stop**     | A second `Stop` logs and returns; `Drop` signals the workers if `Stop` was never called, so no worker outlives the pool                                    |
| **Bounded concurrency** | Worker count is configurable and `WithWorkerCount(0)` is refused and replaced by `num_cpus::get().max(2)`, so a pool always has at least two workers       |
| **Decoupled design**    | The `Queue` module is generic and independent; a task cannot name a deque that disagrees with its priority                                                 |
| **Bounded drain**       | Workers finish queued tasks before exiting, within the per-worker stop timeout.                                                                            |

---

## Compatibility 🔌

Echo is designed to be compatible with:

| Target                  | Integration                                                                                                                                            |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Mountain** ⛰️         | Primary consumer - submits `ActionEffect`-derived futures via `Submit(Future, Priority::Enum)` and checks `Scheduler::InWorker::Fn()` before child effects |
| **Common** 🧩           | Shared types and `Telemetry::Capture::Event`; `ActionEffect` is a Common/Mountain pattern, not part of Echo                                            |
| **Any `Tokio` runtime** | Echo spawns workers with `tokio::spawn` and integrates with any `Tokio`-based `Rust` application                                                       |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.echo.editor.land/)** 📖
- [Architecture](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md) -
  work-stealing mechanism, priority system and configuration

---

## Related Documentation 📖

- [Deep Dive](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth technical details of the work-stealing algorithm
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Echo/tree/Current/CHANGELOG.md) -
  version history
- **Mountain** ⛰️ - primary consumer, native `Tauri` desktop shell -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Common** 🧩 - shared abstract foundation and telemetry -
  [GitHub](https://github.com/CodeEditorLand/Common)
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

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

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

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Echo) |
[Report an Issue](https://github.com/CodeEditorLand/Echo/issues) |
[Security Policy](https://github.com/CodeEditorLand/Echo/security/policy)
