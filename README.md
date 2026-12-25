# fs-module-message

The message module: a message is a note in a conversation, with attachments as references to media objects, never copies. The message core of the old program fs-messages lives here as crate `fs-message`; the AI guard is its own module (fs-operators-guard-actors); mail, Matrix and other providers are connection packages.

## Status

First slice, not released: the legacy core (`fs-messages-core`) moved in as crate `fs-message` with all its tests, building on the old dependency pins. It is not yet a module (no module trait, no catalog) and not yet adapted to the 0.7.1 contracts; see CHECKLIST.md and `crates/fs-message/README.md`. Mail and Matrix connections are separate packages.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
