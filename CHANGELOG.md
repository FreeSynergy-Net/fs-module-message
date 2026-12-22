# Changelog

Version = tag.

## Unreleased

- Adapted to the released shapes (not released): `fs-objects` 0.5 and `fs-kernel-interfaces` 0.8 from the registry `freesynergy` instead of the old git pins. All 199 tests pass unchanged in number. The real drift was small (not the 41 sites of the first estimate): a new `Error::Model` variant (ids parse with `ModelError`), a store needs an owner (the test helpers open an owned store), `OpenOptions` and `EncryptionKey` are built with their builders, and the one test `Store` implements `write_by`. Written with AI help (Claude Sonnet 5.5, controller C13).
- First slice (not released): the legacy core (`fs-messages-core`, 12,115 lines, 199 tests) moved in as crate `fs-message` on the old pins (`fs-interfaces` v0.0.27, `fs-objects` v0.0.6). Tests unchanged apart from the crate rename.
