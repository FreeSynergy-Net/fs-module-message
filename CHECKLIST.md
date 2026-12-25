# Checklist: fs-module-message

- [ ] 25.12. Review cards (25.12.2026) on the race closes: (C2) is DONE in code (a remove closes every stay of the person narrow when any is narrow, "false wins" as `settle`, the survivor of the smallest id included; rows removing_a_person_with_a_shared_duplicate_leaves_no_history_on_any_stay and removing_a_person_narrows_a_shared_survivor_beside_a_narrower_duplicate, eight rounds each for both id orders); (C1) is open: after the narrowing of the survivor answers a conflict twice, the duplicates are closed but the survivor stays shared (the history is readable until the next add or remove touches it): name it in the compensation card and settle again on the next read.
- [ ] 25.12. Review cards (25.12.2026) on the participant words; (1) to (4) are DONE in code (the cap is checked again after the write and an add over the cap closes its own stay; the stricter `shareHistory` wins a race; a closed new stay answers a conflict; the starter is the creator while in, else the first joined; only the starter rule has a row, the race paths cannot be driven by one caller and wait for the any-person rights rule), (5) and (6) are open: (1) `MAX_PARTICIPANTS` can be passed by one when two different persons are added at once (the count is read before the write): settle counts too, or the rule is checked after the write. (2) Two racing adds of one person that differ in `shareHistory`: the survivor follows the smallest id; the stricter flag must win (`false` wins). (3) `settle` answers an empty record id when a concurrent remove closed the new stay: answer a clash instead. (4) Once the starter has left, nobody can remove another person: write the rule down, or let the next oldest participant remove. (5) "Delete is the author's act" for the Message and Conversation trash sets is only a comment (harmless under owner-only rights); it is a MUST on the head that brings the any-person rights rule. (6) A re-add with `shareHistory` gives back all history: name it in the M4 rule text.
- [ ] 25.12. User decision, open: who may open the whole history to a newcomer: any participant (today), only the creator, or a conversation setting.
- [ ] 25.12. CONSUMERS of the crates this conversion keeps (core rule 3: they die only in the wave of their consumers): `fs-module-message-contract` is used by fs-module-guard (crate fs-guard: EngineGuard, SenderLookup, MessageReads, GuardAttach); it dies in the guard conversion, when those ports move to the guards side (fs-kernel-guard-contract, C6 with C4). `fs-message` (the old core with the provider trait) is used by fs-connection-mail and fs-connection-matrix (count 2, registry 0.2); it dies with their conversion. Nothing is wrapped meanwhile; this head changes neither crate.
- [ ] 25.12. `message.send-many` returns later as a native (A1 25.12.): the pure order of work is `fs_message_rules::send_many` (rows green); needs the native over the store (find-or-create of each 1:1) and the sheet command back; musts N1 and the cards of the old lines below stay.
- [ ] 25.12. Two-person chat: the host rights catalog has only `owner-only` (one person per process); the rule "any person of this installation" is owned by C5/C6. Until then the natives are proven with the owner as the only caller.
- [ ] 25.12. After the conversion lands: the unfreeze of this repo needs two rows (A1); then the pin of the person directory (LocalDirectory >= 0.6.3) comes in the first normal head, and participants are checked against it instead of by shape.

Idea: module-message = conversations and messages (AS2 Note); the core/guard code MOVES in from the legacy program fs-messages; providers are connection packages.

These are the open items for this repo.

- [x] MB-5: MOVE the core of fs-messages into this module (code and tests move; the guard went to fs-module-guard) - core moved as crate fs-message with all 199 tests, 14.12.2026
- [ ] 23.12. message.send-many NATIVE (M-3) musts and cards from the rows on 36ce857a/this head: N1 no conversation is created for a refused recipient (ALL send checks run before the find-or-create of the 1:1); N2 the native sends as the in-person caller seat; (Advisor1) MAX_RECIPIENTS = 100 becomes data (data/limits.toml like the event module's people limit) and the native logs the REAL cause of a refused recipient for the owner (the uniform reason hides store failures); (Advisor2) K3 per-sender budget over time (data) so a loop of calls is no spam path; (Advisor4) K1 per-person send rate as data, K2 byte bounds for the list and the body.
- [ ] 23.12. message.send-many: sheet command, texts and the pure order of work (`fs_message_rules::send_many`) are done (c2); OPEN: the native that implements `Delivery` over the store (find-or-create the untitled 1:1 as `conversation.create` with `with` does, then send with the checks of `message.send`: rights, circle rules, the bar of the kind), with tests: an existing 1:1 is reused (no second conversation), a person without a conversation gets one; comes with the natives M-3 (host hybrid API released first). The event module calls it from `event-cancel-notify`.
- [ ] 23.12. Before a door client implements `GuardWrites`: `place_question` with an explicit conversation must be limited to the guard's own or the engine's own conversations, with a kit row (`check_writes`) that refuses a foreign one. Today the real port loads any conversation, which is fine in-process only (advisor card K1).
- [ ] fs-messages gets "replaced by" this module (after the mail and Matrix moves)
- [ ] a local test provider: the in-box route replaces it for local people (decided 23.12.): M-1 done (LocalDirectory, judge, kit rows); `LocalProvider` (in memory, for tests and demos of the remote route) is written (5 rows); M-3..M-5 per ideas/NOTE-message-module-kinds.md
- [x] licence files like the sibling repos - 14.12.2026
- [x] adapt to the released contracts (fs-objects 0.5, fs-kernel-interfaces 0.8; real drift 7 literals + 1 impl, all 199 tests pass) - 23.12.2026
- [ ] module trait and catalog (service crate, commands, forms, texts): the sheet, the two forms (`rows` of Conversation and `rows` of Message as the thread; a real `thread` form is a card at fs-kernel-forms), the texts and `sheet/samples.toml` are written and tested; OPEN: the service crate with the five natives (M-3) and the hybrid release mode of the tool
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

- [ ] 23.12. BLOCKER before the first start or the first tag (B1, advisor 3): `sees` per record on every read path, enforced by the host; host main has no `sees` key yet, so the Message `rows` form must not be served before it exists. Kit row: a non-participant reading the thread gets NotFound.
- [ ] 23.12. BLOCKER before the first start or the first tag (B2, advisor 3): `ai_access` as data on every command and host word, enforced through the host's `audience_of`; a row in `tests/sheet.rs` checks that every command carries it.
- [ ] 23.12. German texts beside `sheet/texts/en.mf2` (K1, advisor 3; helper translation, proofread day by day).
- [ ] 23.12. The AI mark is drawn by the component's actor mark, not shown as the raw column `aiMarked` (K2, advisor 3): card at C14 (fs-kernel-components).
- [ ] 23.12. `sheet/forms.json` in TOML, if the sheet reader takes it (K3, advisor 3).

- [ ] 23.12. `Visibility` and the other rule objects of `fs-message-rules` are the kit ORACLE only, never a second rule set on a read path (advisor 1): once the host decides `sees`, a kit row compares the host's answer with the oracle for the same stay.
- [ ] 23.12. `sharedHistory` is set by the adding native from the conversation's policy, never by the joiner (advisor 1): kit row that a joiner's argument is refused or ignored.

## Feature cards (23.12.2026): messages, ordered by value; `standard` = all or almost all of Element, Signal, Slack, Teams, Telegram, Mattermost have it, `extra` = more than the standard set. List: .scratch/ideas/FEATURES-messages-2026-12-23.md. Program cards (views, components) are in the CHECKLIST of fs-messages.

- [ ] 23.12. [standard] #1 Direct, group and channel conversations (list and open): Conversation (form chat|channel) + Membership; participants may be persons, groups or AI actors (Actor reference); list = the object host's generic list, no own list form.
- [ ] 23.12. [standard] #2 Send and reply (threads): native message.send (the judge) with in_reply_to; the thread is a view of the Conversation kind.
- [ ] 23.12. [standard] #4 Edit and delete own message: host words set/trash on Message, author-only door rule, delete human_only with expect=required; edit history later (Versioned).
- [ ] 23.12. [standard] #5 Unread markers and mark as unread: ReadMark kind (sees = reader only): read word over the caller's marks, native message.mark-read; mark-unread removes the mark.
- [ ] 23.12. [standard] #7 Mentions: owned part `mentions` (references to Actors) on Message; notification trigger for the mentioned; picker = person picker component of fs-kernel-components.
- [ ] 23.12. [standard] #8 Reactions: owned part `reactions` (emoji text + actor, one per actor and emoji); host part words, no native.
- [ ] 23.12. [standard] #9 Attachments: files and images: owned part `attachments` = references to media objects (fs-module-files, fs-module-picture), never copies.
- [ ] 23.12. [standard] #10 Search messages and people: Searchable facet of Message/Conversation (host search word), filters by conversation, author, date; people search = fs-module-person.
- [ ] 23.12. [standard] #11 Invitations and joining: Membership with state invited|joined|left; native conversation.add-participant; invitation to a remote address through a provider route.
- [ ] 23.12. [standard] #13 Pin messages: a link of the Linkable facet Conversation -> Message with role pinned (no new kind).
- [ ] 23.12. [standard] #16 Typing indicator: not stored: a short-lived event on the conversation feed (Observable); privacy: off by default per person, setting profile.
- [ ] 23.12. [standard] #17 Forward: native message.forward: a NEW message with a link `forwarded_from`; the judge applies to the new recipients; the original author is named.
- [ ] 23.12. [standard] #18 Roles and moderation (kick, restrict, report): roles come from fs-module-group (nesting, owner); natives remove-participant and message.report (report goes to the guard module); no own role table.
- [ ] 23.12. [standard] #19 Blocking and spam protection: a block relation per person in fs-module-person; the judge refuses delivery from a blocked sender; unknown remote senders go to a request list.
- [ ] 23.12. [standard] #21 Presence and status: member.status (C10, NOTE-member-status.md) read by the participant list; no own presence store.
- [ ] 23.12. [standard] #22 Voice and video calls with screen share: a call is a link from the Conversation to a studio/conference object (fs-module-broadcast family); the message module only holds the link and the ring; out of slice 1.
- [ ] 23.12. [standard] #23 Export of a conversation: AS2 export (our format rule), plus mail/mbox where the provider needs it; the export codec exists in fs-message (export.rs).
- [ ] 23.12. [standard] #25 Retention and disappearing messages: Trashable + a retention profile per conversation (named profile, §7a.11); purge by the host's purge word; default = keep.
- [ ] 23.12. [standard] #26 Bridges to mail, Matrix, Discord, Telegram: providers behind the Provider trait (connection packages fs-connection-mail, -matrix, -discord); one conversation can have a provider route.
- [ ] 23.12. [extra] #27 Translation per message: our translation module (fs-module-translation): a link Message -> translation; the program shows the translated body next to the original; the language of the reader from the person profile.
- [ ] 23.12. [extra] #28 Message to task: native message.to-task creates a Task in fs-module-task with a link back (Linkable); the task shows its source message; no copy of the text, a reference.
- [ ] 23.12. [extra] #29 Poll in a conversation: a Survey of fs-module-survey linked to the Conversation; the message shows the question and the result view; the survey rules (anonymity) apply, not new ones.
- [ ] 23.12. [extra] #30 Chat on any object (comments): a Conversation whose context is any object (document, task, survey, picture): the unifying form of fs-module-comment; one thread view everywhere.
- [ ] 23.12. [extra] #31 Message to calendar entry: native message.to-event creates an entry in fs-module-event/fs-calendars from a date in the message, with a link back.
- [ ] 23.12. [extra] #32 Scheduled send, snooze and reminders: a scheduled Message is a draft with a send-at time; a workflow trigger of fs-module-clock sends it; reminder = a ReadMark-like `remind-at` held by the person (workflow, not code).
- [ ] 23.12. [extra] #33 Saved messages and bookmarks: a link Person -> Message with role saved (Linkable, sees = the person only).
- [ ] 23.12. [extra] #34 Open AI participation: AI actors as participants only through a human grant of the conversation; every AI message carries ai_marked; the guard decides tool calls (barred in slice 1).
- [ ] 23.12. [extra] #35 Help requests from a conversation: a conversation can become a help request in fs-module-helpdesk with its on-duty claim rule; one object, no copy.
- [ ] 23.12. [extra] #36 Workflows on messages (bots, slash commands, webhooks): a message event (Observable) starts a workflow (descriptive data); slash commands are commands of the commands palette; incoming webhooks through fs-connection-http; no bot framework of our own.
- [ ] TAG GATE (Advisor1, 23.12.): host kit rows for the history window of `sees` on Message: a later joiner does not see earlier messages unless `sharedHistory`; a leaver sees nothing after `leftAt`; a non-member sees nothing (rows in the object host kit or in this repo's service tests once the natives crate exists).

## Cards taken over from the old central list (audit 23.12.2026, triaged by c2; DONE and OBSOLETE cards were dropped)
- [ ] 23.12. (audit of the old list, triaged by c2) Shared thread for people and AIs (Zed/Delta model, AS2 history, CRDT) — later idea, no code
- [ ] 23.12. (audit of the old list, triaged by c2) Re-cut userbot approval for ~2,500 groups — needs the Telegram plan; no SendAs/moderation code in crates (grep: none)
- [ ] 23.12. (audit of the old list, triaged by c2) Foreign service sets the outer limit; plugin reports rights per group — no code (grep for SendAs/Moderate: nothing)
- [ ] 23.12. (audit of the old list, triaged by c2) Five required rules in the moderation contracts before M1..M6; AI never gets Moderate/SendAs — no moderation contract exists in this repo; unverified elsewhere
- [ ] 23.12. (audit of the old list, triaged by c2) Extend M0 and prove three facts on the Bot API path — no code; Telegram module not checked out
- [ ] 23.12. (audit of the old list, triaged by c2) Rewrite M3 (ForeignLink, MandateBatch, redeem) with security review — no such types in the repo (grep none); note the CHECKLIST uses "M-3" for message.send-many natives instead (different M-3); naming clash, unverified plan
- [ ] 23.12. (audit of the old list, triaged by c2) Correct the plugin cut: fs-module-telegram, fs-module-message, messenger.transport, fs:provides — plan document card; unverified
- [ ] 23.12. (audit of the old list, triaged by c2) SendAs target limit in message cut (only module message builds Outgoing) — crates/fs-message/src/provider/outgoing.rs exists; no SendAs rule; message.send-many commit f0c05a8 adds checks for sending but not SendAs
- [ ] 23.12. (audit of the old list, triaged by c2) Three-level display on every conversation (E2E, provider-readable, public) — no code found
- [ ] 23.12. (audit of the old list, triaged by c2) Decide how to answer senders with no key; then extend H10 with YouTube/GitHub terms — decision, no trace
- [ ] 23.12. (audit of the old list, triaged by c2) Support communication across many channels (later) — vision card; CHECKLIST.md 15.12. connection fan-out card covers it
- [ ] 23.12. (audit of the old list, triaged by c2) Phone calls via livekit/sip (later) — no code
- [ ] 23.12. (audit of the old list, triaged by c2) Review the cut of messages into nine units, starting with message and connection — the cut is partly executed (fs-message, fs-message-rules, fs-module-message-contract); review not recorded
- [ ] 23.12. (audit of the old list, triaged by c2) Decide how group calls are recorded — decision, no trace
