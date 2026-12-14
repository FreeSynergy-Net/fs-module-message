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

Prepared with the help of an AI assistant (Claude).
