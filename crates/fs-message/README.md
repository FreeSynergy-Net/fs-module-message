# fs-message

The message model of the message module: one model for conversations and messages over `fs-objects`, encrypted only, providers as strategies. It is the core of the old program fs-messages, moved here with all its tests (15 in `src`, 184 in `tests`), unchanged apart from the crate rename (`fs-messages-core` to `fs-message`, lib name `fs_message`). It builds on the OLD pins (`fs-interfaces` tag v0.0.27, `fs-objects` tag v0.0.6) for now; the adaptation to the 0.7.1 contracts is a separate step.

Layout: `src/model/` (the value types), `src/repo/` (the store-backed repository), `src/provider/` (the provider trait and its values), and the top-level flows (ingest, send, drafts, export, receipts, cool-down).

## Which types stay here, which move to a contract later

Marked for the contract `fs-kernel-message-provider` (they describe what a connection hands over and takes; they stay here until the contract is released):

- `RawMessage`, `Outgoing`, `FetchBatch`, `SendReceipt`, `ProviderCursor`, `TurnScope`, the trait `Provider` (all in `src/provider/`)
- `Kind`, `Encryption`, `DeliveryState` (in `src/model/kinds.rs`; the part a connection needs moves, module-local kind rules stay)

Marked for the contract `fs-kernel-guard`: the tool-call values (`src/model/tool_call.rs`) and the guard port (`src/guard_hook.rs`, `src/repo/guard_port.rs`).

Module-local (they stay in this module): `Conversation`, `Message`, `Account`, the kinds of conversation and message, attachments, drafts, search, events, plans, usage, the ingest rules and the "encrypted only" rule.

## Rules

- Pattern: Facade (`Messenger`) plus Repository over `fs-objects`; providers are Strategy objects.
- No network, no UI, no mail or Matrix words: connections are separate packages.
