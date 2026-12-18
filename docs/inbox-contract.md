# Transactional inbox contract

The existing Event/EventState wire shapes and SQLite semantics are retained.
The portable trait is available with default-features=false. WIT is a
review-stage transport-independent interface; host adapters must bind
authorization and transactions. The host scopes a selected inbox, never
accepts arbitrary storage paths or credentials.

receive returns true only for the first atomic receipt + Waiting; duplicates
with semantically identical Event values return false, conflicts fail.
record is additive and idempotent by event and state; unknown events fail.
pending and replay return up to min(limit,100), ordered respectively by
local sequence and canonical UUID. replay is not a chronological feed.
Acknowledgement is idempotent for a sequence in this selected inbox only.
Do not infer exactly-once side effects or global ordering. Acknowledgement
is not deletion, approval, a signature, or a Frog task transition.

JSON codecs must preserve event semantics. A browser alpha may refuse
numbers outside its declared exact integer profile, rather than silently
rounding them. WIT s64 sequence is distinct from JSON Number; use an explicit
decimal-string DTO when projecting full-width values to JSON. Future typed
event schemas are additive. The fixture uses common safe integer inputs.
Frog's single-writer event mirror and operation planning are complementary;
its workspace/remote_id identity is not interchangeable with event_uuid.

The native SQLite adapter is the existing implementation of the trait.
No storage migration or change to its API is needed. No claim is made that
a synchronous WIT host can directly invoke asynchronous IndexedDB.

The WIT method `%record` uses an escaped keyword; its logical name remains
`record`. This is a syntax correction, not a new ABI name or semantic version.
CI parses both packages independently of the Rust tests:

```sh
wasm-tools component wit wit/host.wit > /dev/null
wasm-tools component wit wit/inbox/inbox.wit > /dev/null
```

Parsing checks the interface, not an implemented inbox host or its durability.

## Explicit backend guarantees

The native `TransactionalInbox::capabilities()` declaration is required. SQLite
provides atomic receipt creation, transactions and local replay while the DB
survives. WAL and FULL synchronous are requested but do not qualify the actual
filesystem, so crash durability is not claimed. Raw byte ranges, cryptographic
confidentiality and independently recoverable replicas are not provided.
The object limit is unspecified, not unlimited. The host JS Map provider also
exposes explicit guarantees, without changing its deployed WIT 0.1 ABI.
