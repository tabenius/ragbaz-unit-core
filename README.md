# ragbaz-unit-core

Small portable Rust crate extracted from `ragbaz-tauri` for reuse across bridge/unit projects.

The repository is described in [`ragbaz.component.json`](ragbaz.component.json)
as `ragbaz.unit-core`. It is a foundational library with no RAGBAZ component
dependencies; repository/ref pins live in
`www.ragbaz/catalog/components.lock.json`, never in dependency edges.

## What it contains

- `protocol` - Falcon<->bridge WS/registration frames, key rotation, typed event state reports with retry sequence.
- `event` - event, state, promise, response meta, blob refs.
- `inbox` (feature `inbox`) - durable SQLite dedup inbox + acknowledgement outbox. Receipt and initial `waiting` report commit before bus delivery; duplicate `event_uuid` is idempotent; conflicting payload rejected; unacked state changes survive restart and retry by sequence.
- `machine_id` - install-stable machine-id strategy (Linux `/etc/machine-id` preferred, fallback to state dir).
- `caps` - `UnitCaps` and probe trait.
- `catalog` - plugin/catalog sync semantics: selectors (`latest/latest-1/latest-2`), sync watermark/cursor, delivery status, manifest/dependency/capability model.
- `types` - minimal type registry/DAG draft for core/plugin types.
- `blobs` - small blob store trait.

## Use

```toml
ragbaz-unit-core = { path = "../ragbaz-unit-core", features = ["inbox"] }
```

```rust
use ragbaz_unit_core::{Inbox, Event, EventState};
```

## Tests

```sh
cargo test --all-features
```

## Lift-now integration notes

- **ragbaz-tauri**: uses this crate as core protocol/inbox source.
- **rebsync/rbq**: use `inbox` pattern for at-least-once peer control messages; use `BlobRef`/object digests alongside `storage::ObjectStorage`; reuse machine-id/caps for fleet metadata.
- **ragbaz-dash/Falcon**: mirror protocol/catalog types in TS/JSON schema; keep same invariants (idempotent event UUID, sequence ack, immutable versions, monotonic watermark, revocation markers, bounded reads, redacted secrets).
- **Pieces/Tauri**: reuse protocol/types for future daemon UI/control; reuse inbox for persistent background jobs; keep Tauri security patterns (capability-gated IPC, registered-snapshot serving, no shell eval).

## Portable and native tiers

Without default features the crate is portable and builds for
`wasm32-wasip2` (wasmtime) and `wasm32-unknown-unknown` (edge, browser):
protocol, events, types, capabilities, catalog and the `MachineId` trait.

- `native` (default): `OsMachineId`, which reads `/etc/machine-id` and mints
  random ids.
- `inbox`: the durable SQLite inbox (bundles C SQLite; native hosts only).

Portable consumers depend with `default-features = false`. CI checks both
wasm targets.

## `ragbaz:host` contract

This repository owns `ragbaz:host@0.1.0` ([`wit/host.wit`](wit/host.wit)):
the capabilities a portable component may import (entropy, clocks, object
storage, HTTP, machine identity, and a `capabilities` query). Every call
returns `host-error` (`unavailable`, `denied`, `disconnected`, `invalid`,
`failed`). **A missing capability is reported, never faked.**

Providers:

- [`hosts/null`](hosts/null): a component exporting every interface and
  answering `unavailable`. Compose it (`wac plug guest.wasm --plug
  null-host.wasm`) so any guest instantiates under wasmtime with no host
  wiring.
- [`hosts/js/host.mjs`](hosts/js/host.mjs): browsers, Node and edge workers,
  for components transpiled by jco (`--map 'ragbaz:host/*=./host.mjs#*'`).
  Web Crypto entropy, `Date`/`performance` clocks, a Map-backed object store
  (not durable unless the caller persists it). Asynchronous backends (fetch,
  R2, KV) are reported unavailable until a JSPI or queued variant exists.
- Native hosts implement the same shapes as Rust traits (for example
  rebsync's `ObjectStorage` in `rbq-native`).

Guests build for `wasm32-unknown-unknown` with `wit-bindgen` and
`wasm-tools component new`, so they import nothing but `ragbaz:host`.
Consumers vendor `wit/host.wit` at a pinned commit. Changing an interface
changes the package version; keep the previous one for a cycle.

```sh
cd hosts/null
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/ragbaz_null_host.wasm -o null-host.wasm
```

## Portable contract additions

Additive, for browser, edge and WASI hosts (see the artifacts repository's
portable-core convergence notes):

- `MachineId::try_get_or_create`: an identity durably stored (atomic,
  no-clobber) or an error; never an unsaved id. `OsMachineId::installation`
  stores an installation identity without the OS fingerprint.
- `HostFacts` and `Fact<T>` (`known`, `unknown`, `unsupported`, `denied`)
  alongside `UnitCaps`; `to_legacy()` returns `None` rather than inventing
  missing facts.
- `BlobReader` and `MemoryBlobs`: reads by verified digest and byte range,
  no filesystem paths or caller-chosen keys.
- `decimal::{u64, i64, option_u64}`: canonical decimal strings for 64-bit
  integers in JSON, exact in JavaScript.
