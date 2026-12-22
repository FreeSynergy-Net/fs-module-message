# Checklist: fs-module-message

Idea: module-message = conversations and messages (AS2 Note); the core/guard code MOVES in from the legacy program fs-messages; providers are connection packages.

These are the open items for this repo.

- [x] MB-5: MOVE the core of fs-messages into this module (code and tests move; the guard went to fs-module-guard) - core moved as crate fs-message with all 199 tests, 14.12.2026
- [ ] fs-messages gets "replaced by" this module (after the mail and Matrix moves)
- [ ] a local test provider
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
