# Checklist: fs-module-message

Idea: module-message = conversations and messages (AS2 Note); the core/guard code MOVES in from the legacy program fs-messages; providers are connection packages.

These are the open items for this repo.

- [x] MB-5: MOVE the core of fs-messages into this module (code and tests move; the guard went to fs-module-guard) - core moved as crate fs-message with all 199 tests, 14.12.2026
- [ ] 23.12. Before a door client implements `GuardWrites`: `place_question` with an explicit conversation must be limited to the guard's own or the engine's own conversations, with a kit row (`check_writes`) that refuses a foreign one. Today the real port loads any conversation, which is fine in-process only (advisor card K1).
- [ ] 23.12. `message_reads.rs` still puts the module's own error text into `unavailable`; give it a code like `guard_writes.rs` (`message-module-unavailable`).
- [ ] fs-messages gets "replaced by" this module (after the mail and Matrix moves)
- [ ] a local test provider: replaced by the core's in-box route (decided 23.12.): M-1 done (LocalDirectory, judge, kit rows); M-2..M-5 per ideas/NOTE-message-module-kinds.md
- [x] licence files like the sibling repos - 14.12.2026
- [x] adapt to the released contracts (fs-objects 0.5, fs-kernel-interfaces 0.8; real drift 7 literals + 1 impl, all 199 tests pass) - 23.12.2026
- [ ] module trait and catalog (service crate, commands, forms, texts)
- [ ] upgrade commits (one per dependency, licence check in the commit)
- [ ] live-server tests before V1 (own Linux workflow, skipped on Windows with a reason)
- [ ] 15.12. After the common connection base (cooperation-platforms plan, revision 9): send and receive through a linked conversation: `message.send` names a conversation and the module picks the linked connection(s) (fan-out via the bridge); incoming messages land as our objects; `message.link` / `message.unlink` connect a conversation to a platform chat; own small package with its own row (mail + Matrix first)

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Copies that leave the owner are recorded as outgoing activities · sent attachments and broadcasts to outside targets are recorded as AS2 outgoing activities; received attachments stay unstated with keep-private only
- [ ] 21.12. Guard module of the messages program needs full review · The AI guard (about 14,600 lines) becomes a module with a full security review
- [ ] 21.12. Message module provider trait MessageProvider · Provider trait named MessageProvider (legacy name taken) for the message provider contract, CN-3
- [ ] 21.12. Move the messages core and guard into a module with a local test provider · mail and matrix connections later
- [ ] 23.12. Guard module depends on `fs-module-message-contract` instead of the old program repo (implement `EngineGuard`, `SenderLookup`, use `MessageReads` and `GuardAttach`); then retire `MessengerRepo` behind a door client
- [ ] 23.12. Contract crate: take `ObjectId` from fs-types if it is there (today fs-objects 0.5 only for the id); in step 3 make the engine write capability a contract trait (e.g. `GuardWrites`) bound on `GuardAttach::Port`, so the guard never names `fs_message::GuardPort`
- [ ] 21.12. One conversion to the wire risk type · The legacy wire risk type stays only at the wire edge, with one conversion function in the message module
- [ ] Gate before any tag or landing of M-3 (natives): the host's hybrid API (`Natives`, `with_natives`) must be RELEASED (fs-object-host 0.3.0, owner C5) and the DEV-ONLY patch block must be gone (CLAUDE.md 4b); the pure rules (`Visibility`, `MayRemove`, `MayAdd`, `MayEdit`, `ReusePair`) are done and need no host.
- [ ] Card: `memberships` is its own kind in slice 1 (host 0.3.0 has no `owned` parts); when `owned` is released it becomes an owned part of the conversation: that is a STORE change (records of one kind become parts of another), acceptable only because no user data exists yet. Message attachments are a card too (none in slice 1).
- [ ] 23.12. K1 (advisor 3, guard switch step 3) the providers-registered check runs outside the lock `install_guard` takes: move it under the same lock
- [ ] 23.12. K2 (advisor 3) `store: Option<StoreIdentity>`: None skips the check, make it an explicit word (own store / no store)
- [ ] 23.12. K3 (advisor 3) `unavailable(&other.to_string())` puts a module error text into the refusal detail: use a fixed code
