# Project Specification: efl-rs

| Status | Architecture and release requirements for the pre-1.0 project |
| --- | --- |
| Current crate versions | `efltk` and `efltk-sys` 0.0.9 |
| First stable target | 0.1.0 |

This document describes the project's purpose, current architecture, public
contracts, known architectural gaps, and the criteria for its first stable
release. It replaces an implementation checklist that no longer matched the
code. Current behavior and required behavior are identified separately where
they differ.

## 1. Purpose

`efl-rs` provides Rust bindings for the Enlightenment Foundation Libraries,
with `efltk` offering an ergonomic, trait-based API for Elementary widgets and
`efltk-sys` exposing generated low-level FFI bindings.

The project should let Rust applications build native EFL interfaces while
using EFL for widget behavior, rendering, layout, and the main event loop. It is
not a new renderer or a replacement GUI toolkit.

### Goals

- Expose the commonly used Elementary widgets and their native capabilities.
- Keep ordinary widget creation and use safe, clear, and consistent.
- Make ownership, invalidation, callback, initialization, and threading rules
  explicit at the Rust API boundary.
- Support Linux, macOS, and Windows where EFL and its development tools are
  available.
- Keep the generated FFI layer separate from the application-facing API.
- Make releases and supported configurations reproducible through CI.

### Non-goals for 0.1.0

- Reimplementing EFL rendering, themes, or widgets in Rust.
- Binding every EFL library or every function in EFL. The high-level crate
  covers Elementary and only the supporting Evas/Ecore functionality it needs.
- Integrating an async runtime such as Tokio.
- Providing visual designer or theme-editor tooling.

## 2. Workspace and dependency direction

```mermaid
flowchart TD
    App[User application] --> API[efltk safe widget API]
    API --> FFI[efltk-sys generated FFI]
    FFI --> Native[EFL Elementary and native libraries]
    API --> Runtime[Event loop, timers, callbacks, Component]
    Docs[Guides, examples, tests, CI] -. specify and verify .-> API
```

Dependencies flow in one direction: `efltk` depends on `efltk-sys`; the sys
crate must not depend on the high-level crate. Applications normally depend on
`efltk`, and use `efltk::prelude::*` for widget extension traits.

### `efltk-sys`

- Uses `pkg-config` to locate the installed `elementary` development package.
- Uses bindgen and `Elementary.h` to generate bindings during the build.
- Links the native Elementary library and exposes generated FFI declarations.
- Reports the detected EFL version. EFL 1.25 or newer is the documented
  baseline; the build currently warns about older versions rather than
  enforcing a hard upper or lower bound.
- Owns platform-specific bindgen configuration and blocklists generated libc
  and EFL internal declarations that should not appear in the Rust interface.

Generated bindings are unsafe, low-level interfaces. `efltk-sys` is not the
recommended API for ordinary widget application code.

### `efltk`

- Owns the public widget handle types, common error types, and extension-trait
  API.
- Translates Rust strings, enums, values, and closures to the native ABI.
- Provides the EFL run loop, `Timer`, `spawn_main`, and the `Component`
  event/state/view pattern.
- Has no required third-party Rust runtime dependency beyond `efltk-sys`.
  Optional widget groups are controlled by Cargo features; application-only
  helper dependencies belong in development dependencies.

The implementation is currently concentrated in `src/lib.rs` and
`src/prelude.rs`. It may be divided into private modules by responsibility as
it grows, while preserving intentional root and prelude re-exports.

## 3. Public API architecture

### Widget wrappers and traits

Concrete widget types (`Window`, `Button`, `Label`, containers, selectors, and
others) are lightweight handles over EFL objects. The prelude groups shared
capabilities into traits such as:

- `WidgetExt`: common object operations, signals, and access to raw pointers.
- `ContainerExt`: adding and managing child content.
- `TextExt` and `InputExt<T>`: text, and a value only when the widget edits one.
  `Button` and `Frame` are not `InputExt`: disabled and collapsed stay on
  `WidgetExt::set_disabled` and `FrameExt::set_collapsed`.
- `OrientExt`, `RangerExt`, and `SelectorExt`: shared widget behavior.
- Widget-specific extension traits: creation and functionality unique to a
  particular widget.

Constructors should be associated with the trait for the relevant widget
family. Builder-style `with_*` methods configure a newly created widget;
`set_*` and getter pairs mutate or inspect existing widgets. Item containers
should use consistent `try_add`, `length`, and `clear` behavior.

### Features

The `web`, `map`, `video`, `photocam`, and `game` Cargo features cfg-gate their
Rust wrappers. They are enabled by default today except `game`;
`--no-default-features` selects the core API. These flags do not change what
`efltk-sys` generates or links: Elementary is still bound as a whole. Feature
flags must remain additive: enabling or disabling one optional widget group
must not silently change the behavior of unrelated widgets. CI should compile
both the minimal and all-feature configurations.

### Error handling

`EflError` and `EflResult<T>` represent invalid strings, empty wrappers, null
native results, invalid indices, and invalid ranges. Fallible `try_*` APIs are
the required choice when values come from users or other external input.

The existing API also contains convenience methods that panic on invalid
strings or return defaults for some failures. These remain compatibility
wrappers during the 0.x series. Before 0.1.0, every fallible native operation
must have a clear result contract, and the behavior of any legacy convenience
method must be documented rather than silently swallowing a meaningful error.

## 4. Native object ownership and invalidation

EFL owns widget and item allocations. Rust wrappers are non-owning handles;
creating or dropping a wrapper does not create or delete the native object.
Containers own child objects, and item collections own their items.

`Default` creates an empty wrapper. Safe widget and item handles are pure
pointers. Liveness is a thread-local set: `del()` removes the pointer before
the native delete, and deletion of a parent removes each child when EFL deletes
that child. `is_set()` is membership in the set. A missing pointer is an empty
handle, and safe methods must not pass it to EFL. Item handles use
`ElmObjectItem`, which is not an `Evas_Object`. Per-object Rust state is stored
in native object data so every alias, including one built by `from_raw` or
`parent()`, sees the same state. The Rust type system does not tie child
lifetimes to parent lifetimes; this runtime set is what prevents safe
operations from using deleted objects. Raw-pointer constructors remain `unsafe`
and must be given a live pointer of the right type on the EFL thread. They
register that pointer; they do not keep a private liveness flag.

This invalidation model is implemented, documented in the memory guide, and
covered by runtime tests for widgets and items. Keep those guarantees covered
as destructive operations evolve.

Raw-pointer constructors for widgets, items, timers, and GL API tables are
`unsafe`. Widget and item constructors must receive a pointer of the matching
native type from the active EFL thread, live at the call. Timer and GL
constructors must remain valid for every use, because those handles are not in
the widget live set.

## 5. Threading, callbacks, and runtime lifecycle

### Threading

EFL objects are confined to the thread that initializes and runs EFL. Widget,
timer, and item handles must remain `!Send` and `!Sync`.

`spawn_main` is intended to marshal work from worker threads to the EFL thread.
It requires a `Send + 'static` closure and uses Ecore's thread-safe main-loop
dispatch mechanism. The closure executes asynchronously on the EFL thread.

### Callbacks

Rust closures passed to C are owned by the corresponding EFL object, timer, or
component mount. Each callback allocation must be released exactly once when
its native owner is deleted or stopped. A Rust panic must never unwind through
an `extern "C"` callback boundary; current callback trampolines use
`catch_unwind` for this purpose.

### Run loop and timers

- `run` initializes EFL, creates and shows the window, runs the main loop, then
  shuts EFL down.
- `run_with_guard` keeps a caller-provided guard alive through the loop and
  drops it before EFL shutdown. Use it for timers and other resources whose
  destructors call EFL.
- `exit` requests termination of the active loop; `run` must not be called
  recursively from a callback.
- `Timer::del()` stops the native timer and releases its callback. Timer
  creation failure must also release the callback allocation.
- `Component::mount` creates the component view and polls its event channel on
  the EFL loop. It returns a `Timer`; callers keep it alive while the component
  should run. The timer stops when dropped and also stops itself when the
  parent widget leaves the live set, so parent deletion does not keep polling
  child handles. `handle` returns `true` when that tick should call `update`.
  If EFL cannot create the timer, `mount` returns an empty timer after the
  view has been built. `Component::run` owns its top-level mount through
  shutdown.

`run_with_guard` checks the return value of `elm_init` and returns an error if
initialization fails. Since `run` delegates to it, initialization failures are
propagated through both entry points.

## 6. `Component` architecture

A component separates four roles:

- `Event`: messages produced by user interaction or application work.
- `State`: the model reduced by `handle`.
- `view`: creates widgets and sends events through a channel.
- `update`: reflects changed model state into existing widgets.

`mount` builds the view, applies initial state, then periodically drains queued
events and calls `update` when `handle` reports that rendering is needed
(`true` from any event in the tick). The mount handle is the owner of this
polling lifetime. Current behavior polls each component's channel on a 160 ms
Ecore timer, including when no events are queued; the cost and latency of that
policy should be measured before scaling it to large numbers of mounted
components. If the parent is no longer in the live set, the timer callback
returns `false` and releases the view before the next `update`.

`State` must implement `Default`. A `mount_with(initial_state)` entry point is
not required for 0.1.0. Do not add further framework abstractions until the
160 ms poll has a measured replacement.

## 7. Build, platform, and configuration support

The minimum Rust version is 1.85 and the crate uses edition 2024. The native
build requires EFL development headers, `pkg-config`, Clang, and libclang.
Platform setup instructions live in `CONTRIBUTING.md`; the tested platform
matrix lives in the README.

CI must cover Linux, macOS, and Windows/MSYS2 and include:

- Minimal-feature and all-feature builds.
- Clippy, formatting, unit tests, documentation tests, and rustdoc generation.
- Compilation of examples.
- A real EFL runtime integration test on a headless Linux display.
- Example smoke tests only when the workflow actually executes them; a skipped
  or early-exiting step does not count as coverage.

Current runtime tests are in `efltk/tests/runtime.rs`; headless setup and
commands are in `.github/workflows/main.yml` and `.github/workflows/make.sh`.
In the current worktree, only `ubuntu-latest` is enabled in the workflow matrix;
the macOS and Windows entries are commented out. The README support matrix must
match the enabled matrix, and all three platforms must be restored before the
0.1.0 platform-support requirement can be considered met.

## 8. Stable-release acceptance criteria

The 0.1.0 release is ready when all of the following are true:

1. The implemented ownership/invalidation guarantees remain documented and
   covered by tests; no safe API path can use a deleted tracked native handle.
2. Cross-thread dispatch has a sound `Send` contract and uses a thread-safe EFL
   mechanism, or the API/docs clearly limit it to the EFL thread.
3. Initialization errors, timer creation failures, callback cleanup, and
   run-loop teardown have defined and tested behavior.
4. Public constructors, feature flags, error behavior, and trait bounds are
   documented. Public API changes for the 0.1 line follow an explicit
   compatibility policy.
5. CI passes on all supported platforms for the documented feature matrix,
   runtime tests, examples, docs, Clippy, and formatting.
6. README, guides, migration guide, changelog, crate versions, dependency pins,
   and published package contents agree with the release.
7. Both crates pass `cargo publish --dry-run`; publish `efltk-sys` before
   `efltk`, then tag the release and publish its notes.

## 9. Recommended order of work

1. Preserve the implemented handle-invalidation guarantees and verify
   `spawn_main` thread-safety; these define what the safe API can promise.
2. Align `run`, `Timer`, and callback error behavior with those
   ownership and threading contracts.
3. Complete fallible API coverage and document legacy convenience behavior.
4. Keep the platform/feature CI matrix and runtime tests truthful and reliable.
5. Organize large implementation modules and finish public API/migration docs.
6. Cut 0.1.0 only after the acceptance criteria above are met.

## 10. Deferred work

The following are not prerequisites for 0.1.0 unless they become necessary to
meet safety or usability requirements: async-runtime adapters, broad bindings
for non-Elementary EFL APIs, accessibility integration, theme-editor tooling,
and a 1.0 compatibility cycle.
