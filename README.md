# ragbaz-unit-core

Small portable Rust crate extracted from `ragbaz-tauri` for reuse across bridge/unit projects.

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
