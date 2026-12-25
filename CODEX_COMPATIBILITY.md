# Codex compatibility

This file records intentional reviews of the Codex app-server API. It is a
provenance log, not a promise that older or newer app-server builds will support
every command: Codex experimental APIs can change between releases.

Use the exact upstream tag and commit that were inspected. When a
`codex-threads` change adopts API additions from a new Codex release, update the
`Unreleased` row in the same change. The release script replaces `Unreleased`
with the released `codex-threads` version in the release commit.

| codex-threads | Codex app release | Upstream reference | Reviewed integration scope |
| --- | --- | --- | --- |
| Unreleased | 0.180.0 | `rust-v0.180.0` (`cc8ab2ea5654c15673ca3095fee461c88429a0c3`) | Extend session startup deadlines, display provider spend, and suggest persistent effort. Retain sections, goal provenance, structured terminal errors, direct-input checks, paginated history, remote TUI settings and reset-credit controls. Deferred work includes read receipts, streaming search, metadata and item paging, side-chat management, scoped provider queries, MCP progress, WebSocket compression, managed checkpoints, attachments, project/environment/worktree administration, delegated turns, predictions, explicit gateway/Bedrock authentication, active-turn settings, user verification, memory administration, section styling, plugin settings, access programs, rollout compression and raw tool rendering. |
| 0.2.4 | 0.146 | `rust-v0.146.0` (`e363b08c9175ac1cbe5893615dd2cb9ddf95043b`) | Persisted thread pin/unpin through `thread/metadata/update`, `thread/list` pin filtering, and `Thread.isPinned` rendering; and direct-input safeguards through `Thread.canAcceptDirectInput`. Persisted occurrence search through `thread/searchOccurrences` remains internally implemented but is not exposed as a CLI command: release 0.146 returns unsupported for legacy-history threads, and legacy remains the default history mode. Experimental fork/history additions remain deferred. Peer `main` already has a post-0.146 persisted-section model that supersedes the boolean pin API; reassess it when targeting a release newer than 0.146 rather than carrying both contracts. |
| 0.2.3 | 0.143 inherited | No newer baseline was recorded | Added provider/source filters, TUI deletion, and detailed rate-limit reset redemption. This release did not document a separate Codex API review, so 0.143 remains the last evidenced baseline. |
| 0.2.2 | 0.143 | `rust-v0.143.0` (`c4d748f586a84a3ed5b6aceb82e9a1db4abb1cda`) | Explicit Codex 0.143 integration update: thread fork, parent/ancestor relationship filters, and expanded reasoning-effort pass-through. |

## Review checklist

For each intentional Codex release sync:

1. Compare the public app-server protocol and app-server README from the last
   recorded upstream reference to the new exact tag or commit.
2. Classify additions as adopted, intentionally deferred, or irrelevant to this
   CLI.
3. Update the table above, `README.md`, tests, and `CHANGELOG.md` in the same
   change as adopted user-facing behavior.
4. Keep deferred items in the newest table row so the next review does not
   rediscover them from scratch.

## 0.180.0 review and verification

Reviewed on 2026-12-25 against the [published CLI release](https://github.com/openai/codex/releases/tag/rust-v0.180.0)
and [OpenAI changelog](https://learn.chatgpt.com/docs/changelog). Compared
`rust-v0.162.1` (`092d3acd6bec3e3a14bdc7e7a2810ab628ab759d`) with
`rust-v0.180.0` (`cc8ab2ea5654c15673ca3095fee461c88429a0c3`).

- [Project instruction loading](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/core/src/agents_md.rs#L65-L107)
  can take five minutes during session initialization. Allow 330 seconds
  for `thread/start`, `thread/resume`, and `thread/fork`, including the
  normal 30-second allowance. Notifications never renew the deadline.
  A timeout still leaves the outcome unknown. No automatic replay is added.
- [Provider usage](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/app-server/README.md#provider-spend-in-account-usage-reads)
  can have null rolling windows. Display `individualLimit` with the original
  decimal strings, unit, reset time, and `spendControlReached`. Keep the
  default-provider read, existing JSON shape, and explicit credit selection.
  No reset credit is inferred from a spending cap.
- The [model catalog](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/models-manager/models.json)
  includes `persistent` for supported models. Completion suggests it and
  effort remains a pass-through value. The sample config inherits the
  server's model by default.
- The [protocol](https://github.com/openai/codex/tree/rust-v0.180.0/codex-rs/app-server-protocol/src/protocol/v2)
  removed `currentTime/read`, which this client never used. Existing
  requests remain valid with `experimentalApi`. The new turn metadata
  leaves turn IDs, statuses, errors and items at the same JSON level.
  Read-state and MCP progress events require no replies. The client
  continues to use uncompressed WebSocket text frames.
- `--no-yolo` leaves approval choices to Codex, including automatic review
  where eligible. This client does not advertise `requiredHumanApproval`
  or answer human checkpoints. It never adds saved side chats to a delete
  request. The server can refuse deletion when they require explicit consent.
  See the table for deferred features.

Linux x86_64 qualification used the published 0.180.0 CLI in a disposable
home with loopback model and usage endpoints. The fixture checked provider
spend without rolling windows, permissions on creation and resume, paginated
occurrence and turn cursors, direct-input state across restart, and the
existing lifecycle, settings, goals, sections, and history checks. Each
debug and release run made two loopback model requests. No live provider,
external proxy, real credit redemption, or macOS runtime was exercised.

Formatting, 219 library tests, 73 mock CLI tests, all 15 opt-in PTY tests
(serial), Clippy across all targets and features with warnings denied, a
no-default-features check, release build, and release-script tests passed.
A separate loopback WebSocket check delayed replies by 32 seconds and sent
unrelated MCP progress. Thread creation succeeded, model listing timed out
at 30 seconds, and the server observed one request of each kind. A held
resume also verified that the TUI can cancel a pending Codex launch and
that a manual load leaves usage refreshes responsive.

## 0.162.1 review and verification

Reviewed on 2026-10-14 against
[`rust-v0.162.1`](https://github.com/openai/codex/releases/tag/rust-v0.162.1)
(`092d3acd6bec3e3a14bdc7e7a2810ab628ab759d`), comparing the public app-server
protocol and README with `rust-v0.156.1`
(`b412ff32c417f855c2b2d1581b77058eed87c84b`). The official latest stable release
endpoint and [OpenAI changelog](https://learn.chatgpt.com/docs/changelog)
identified 0.162.1. Work starts from the unmerged `fix/codex-0.155.1` branch
at `f12f225`, which already includes the 0.155.1 and 0.156.1 integration.

- **Goal provenance adopted:** `thread/goal/set` and `thread/goal/clear`
  accept `origin: user|automatic`. The CLI exposes `--origin`, defaulting to
  `automatic`; user-origin objective/status changes and clears enter replayed
  user context before goal runtime effects. Automatic edits update state
  without creating user authorization. Budget-only edits do not create a user
  instruction even with user origin. No older request shape is retained.
- **Terminal errors adopted:** Codex can now return a structured `Turn.error`
  for an interrupted turn, including `codexErrorInfo: tooManyDenials`. Live
  completion and history polling retain the complete error in terminal events
  and final JSON. Human output and the TUI show its message, and the TUI keeps
  the server's interrupted status instead of converting it to failed.
- **Compatible history and model surfaces:** `partial_answer` agent messages
  already pass through existing transcript/stream handling; occurrence search
  now includes partial and final answers. Raw turn JSON preserves `rootTurnId`.
  Thread read, turn-list pagination, sections, settings, turn controls, model
  listing, rate-limit reads, and reset-credit consumption retain the fields
  this CLI uses. Removal of `modelProvider/capabilities/read.namespaceTools`
  does not affect this CLI, which does not call that method. Gateway
  authentication failures use existing RPC error handling.
- **Deferred or unrelated additions:** item-anchor cursors are additive to
  `thread/items/list`, which this CLI does not expose. Delegated
  `parentTurnId`/`rootTurnId` submission, thread predictions, attachment-owner
  queries, explicit gateway and Bedrock authentication, worktree/environment
  administration, plugin/MCP metadata, realtime output modality, and backend
  reasoning settings remain outside this update. The previous deferred
  features remain listed in the newest table row. Permission and section
  request shapes need no further migration.
- **Model examples:** configuration examples and the live smoke default use
  `gpt-6.1-sol`, following the current OpenAI changelog's October 14 guidance
  for GPT-5.5 retirement in ChatGPT-authenticated Codex. The reviewed release
  also bundles `gpt-6.1-sol` in `codex-rs/models-manager/models.json` and selects
  `openai.gpt-6.1-sol` as its provider default. Callers can select another
  available model through config or `CODEX_MODEL`.
- **Qualification:** the offline harness requires exactly 0.162.1 and uses a
  disposable home plus a loopback Responses fixture. It checks model listing,
  partial/final answer history and search, direct turn lineage, automatic
  versus user-origin goals, replayed user context after restart, thread
  lifecycle, settings, forks, sections/order, and archive/unarchive. It makes
  exactly two model requests to the fixture, with no account credentials or
  live provider usage. The socket startup deadline is 15 seconds to avoid the
  previous five-second allowance failing under test load.

Validation on Linux x86_64: formatting, 210 library tests, 73 mock CLI tests,
all 14 opt-in PTY tests (serial with `TOKIO_WORKER_THREADS=2`), Clippy across
all targets/features with warnings denied, a no-default-features build check,
the release build, and the expanded real-Codex offline smoke passed. The smoke
passed for both debug and release binaries with exactly two loopback model
requests per run. Release compatibility script tests and harness syntax checks
also passed. This qualifies the isolated Linux fixture; it does not establish
macOS, live-provider, or externally operated server qualification.

## 0.156.1 review and verification

Reviewed on 2026-09-24 against `rust-v0.156.1`
(`b412ff32c417f855c2b2d1581b77058eed87c84b`), comparing the public app-server
protocol with `rust-v0.155.1` (`be2951ea34f0d295ed0becf97079f92fa5f6950e`).
No runtime changes or minimum-version gate are needed for the APIs this CLI uses.

- **Socket endpoints:** the Unix transport introduced in 0.156.0 exposes the
  configured socket path as a symlink to a socket in Codex's protected daemon
  directory. Existing `UnixStream::connect` calls follow it. Keep the configured
  endpoint instead of storing the resolved target; endpoint-based local state
  continues to use that configured identity. Mock CLI coverage checks both named
  servers and direct `--connect` paths. The real-Codex smoke asserts a symlink
  resolving to a socket on initial startup and after app-server restart.
- **Protocol:** removal of `thread/rollback` does not affect this CLI, which
  never called it. Optional disabled-plugin settings, access-program metadata,
  file-backed image inputs, collaboration-mode metadata, and MCP app presentation
  fields require no changes to existing text commands. Plugin controls, access
  programs, attachment features, and the new `rollout/compress` administration
  method remain deferred, along with the features listed in the 0.155.1 review.
- **Qualification:** `smoke/offline_codex.mjs` now requires exactly 0.156.1.
  The Linux x86_64 offline fixture covers turns, messages, occurrence search,
  settings, goals, forks, sections/order, restart/resume, and archive/unarchive
  without credentials or live provider capacity. This does not qualify macOS,
  live providers, or externally operated servers.

Validation on Linux x86_64: formatting, 206 library tests, 71 mock CLI tests,
Clippy across all targets/features with warnings denied, the release build,
and the real-Codex offline smoke passed. The first real-Codex run exceeded its
five-second startup allowance while other tests ran; the standalone run passed
with two loopback model requests. The unchanged optional PTY suite had varying
timeout failures in parallel and serial runs. A serial run with
`TOKIO_WORKER_THREADS=2` passed 11 of 14 tests; history paging, detail refresh,
and preview reuse timed out. This review does not claim a clean PTY suite.

## 0.155.1 review and verification

Reviewed on 2026-09-22 from the exact 0.146.0 and 0.155.1 release trees.
GitHub's latest stable release endpoint identified 0.155.1 on that date.
No minimum-version handshake gate or older wire-shape fallback is introduced;
the current commands use the reviewed API and report unsupported operations
from other app-server versions normally.

- **Sections:** the boolean `isPinned` request/response contract is retired.
  `threadSection/list`, `create`, `update`, and `delete` manage independent
  records; `thread/section/move` requires a nullable `sectionId`. List omission
  means all threads, explicit null means unsectioned, and an ID selects a
  section. Section membership and ordering remain server-owned.
- **History:** app-server `request_processors/thread_processor.rs` defaults new
  non-ephemeral threads to paginated history when the store supports it.
  Local stores with a state database support this; occurrence search still
  rejects legacy history. No automatic history migration or local rollout
  parsing is performed. Search results retain item IDs, turn IDs, match ranges,
  and exact history cursors.
- **Turns and transport:** `turn/start` returns the authoritative started or
  steered turn ID. Polling must not substitute another turn with the same
  prompt. Unrelated notifications, including stored attachment updates, are
  accepted without changing response correlation. A draining refusal is known
  rejected; timeout or connection loss is not proof that a mutation failed.
- **Remote Codex TUI:** upstream `tui/src/app/config_persistence.rs` rejects
  permission CLI overrides on remote resume. The app-server settings mutation
  happens before launch, and failures prevent launch. `--no-yolo` leaves
  permissions untouched. This is independent of this CLI's own Ratatui browser.
- **Compatible existing APIs:** thread creation, loading, listing, search,
  naming, deletion, settings, fork, archive, turn control, goals, model listing,
  rate-limit reads, and reset-credit consumption retain the request fields this
  CLI uses. Additional metadata is preserved in JSON output where that output
  projects the corresponding server objects. User/assistant transcript views
  continue to focus on message items rather than treating tool outputs as
  assistant messages.
- **Deferred features:** stored attachment records, project/environment and
  memory administration, account verification, active-turn settings changes,
  native section appearance controls, and additional tool-item rendering are
  outside this update. Existing local annotations remain local annotations.

`smoke/offline_codex.mjs` verifies the compiled CLI against the exact reviewed
Codex executable in a disposable home with a loopback Responses fixture. It
checks real turn completion, messages and occurrence search, settings, goals,
forks, sections and their ordering, restart persistence/resume, and archiving.
It uses no account credentials or live model capacity. Deterministic unit,
mock-transport CLI, and opt-in PTY tests cover the other changed paths. This
review does not establish live-provider, macOS, or externally operated remote
server qualification.

Validation completed on Linux x86_64: formatting, 206 library tests, 70 binary
mock integration tests, all 14 opt-in offline PTY tests, Clippy across all
features/targets with warnings denied, a no-default-features build check, and
an optimized release build. The real-Codex offline smoke passed for both debug
and release binaries with exactly two loopback model requests.
