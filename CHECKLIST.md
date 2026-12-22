# Checklist: fs-module-message

Idea: module-message = conversations and messages (AS2 Note); the core/guard code MOVES in from the legacy program fs-messages; providers are connection packages.

These are the open items for this repo.

- [x] MB-5: MOVE the core of fs-messages into this module (code and tests move; the guard went to fs-module-guard) - core moved as crate fs-message with all 199 tests, 14.12.2026
- [ ] fs-messages gets "replaced by" this module (after the mail and Matrix moves)
- [ ] a local test provider
- [x] licence files like the sibling repos - 14.12.2026
- [ ] adapt to the 0.7.1 contracts (message provider contract, guard contract; the 41 construction sites of changed API)
- [ ] module trait and catalog (service crate, commands, forms, texts)
- [ ] upgrade commits (one per dependency, licence check in the commit)
- [ ] live-server tests before V1 (own Linux workflow, skipped on Windows with a reason)
- [ ] 15.12. After the common connection base (cooperation-platforms plan, revision 9): send and receive through a linked conversation: `message.send` names a conversation and the module picks the linked connection(s) (fan-out via the bridge); incoming messages land as our objects; `message.link` / `message.unlink` connect a conversation to a platform chat; own small package with its own row (mail + Matrix first)

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Copies that leave the owner are recorded as outgoing activities · sent attachments and broadcasts to outside targets are recorded as AS2 outgoing activities; received attachments stay unstated with keep-private only
- [ ] 21.12. Guard module of the messages program needs full review · The AI guard (about 14,600 lines) becomes a module with a full security review
- [ ] 21.12. Message module provider trait MessageProvider · Provider trait named MessageProvider (legacy name taken) for the message provider contract, CN-3
- [ ] 21.12. Move the messages core and guard into a module with a local test provider · mail and matrix connections later
- [ ] 21.12. One conversion to the wire risk type · The legacy wire risk type stays only at the wire edge, with one conversion function in the message module
- [ ] 22.12. E5 Release first: tag and registry line for crate fs-message, so fs-connection-mail and fs-connection-matrix can pin a VERSION instead of the git rev 88b07fe (their comment: dev pin until the next module tag). They also pin fs-objects v0.0.6 and fs-interfaces v0.0.27 by git tag (registry has fs-objects 0.4.0 and fs-interfaces 0.7.18): a code adaptation of the connections follows the release (design-error review E5).
