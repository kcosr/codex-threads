# codex-threads Smoke Tests

Deterministic mock smoke coverage lives in `tests/mock_smoke.rs` and runs as
part of `cargo test`. Those tests launch mock Codex app-servers over Unix
domain sockets and TCP WebSockets and exercise the compiled CLI binary,
including configured and direct connections through a symlink socket endpoint.

This directory contains opt-in live smoke checks against a real Codex
app-server.

## Offline real-Codex qualification

Build the CLI and point the harness at the exact reviewed 0.180.0 executable:

```bash
cargo build --locked
CODEX_BIN=/path/to/codex node smoke/offline_codex.mjs
```

Node.js 24 or newer is required. `BIN` can select a different compiled
`codex-threads` executable. Every child process, including the version check,
runs in a disposable workspace with an isolated Codex home and state directory.
A loopback HTTP fixture serves two model responses and a monthly provider usage
report without account credentials or live provider usage. Temporary processes
and state are cleaned up on completion.

The harness checks real request parsing, model listing, settings, turn streaming,
partial and final answers, direct turn lineage, forks, section lifecycle and
ordering, and archive/unarchive. The checks below cover additional behavior.

- `usage` and `usage --json` show a reached provider spending cap and exact
  decimal amounts when there are no rolling windows or reset credits.
- A paginated occurrence search returns a cursor that opens the matching turn
  and item in `show`.
- The configured Unix socket symlink resolves on startup and restart. Direct
  input eligibility is unknown while the thread is unloaded and restored on resume.
- The first turn's model instructions reflect the server's workspace sandbox
  under `--no-yolo`. The resumed turn uses the CLI's default full access.
- Explicit user goal edits survive restart as model-visible user context.
  Automatic edits do not add user authorization.

## Live Smoke

Use the running app-server endpoint:

```bash
CODEX_ENDPOINT=unix:///var/run/user/1000/codex.sock smoke/live_smoke.sh
# or
CODEX_ENDPOINT=ws://127.0.0.1:8765 smoke/live_smoke.sh
```

For an authenticated WebSocket app-server, provide one token source:

```bash
CODEX_ENDPOINT=ws://127.0.0.1:8765 \
CODEX_AUTH_TOKEN_ENV=CODEX_APP_SERVER_TOKEN \
smoke/live_smoke.sh

CODEX_ENDPOINT=ws://127.0.0.1:8765 \
CODEX_AUTH_TOKEN=literal-token \
smoke/live_smoke.sh
```

The script:

- builds the CLI if needed;
- writes a temporary config with one `live` server plus model defaults;
- writes `auth_token_env` or `auth_token` when requested for WebSocket smoke
  testing;
- runs `servers ping`, `models`, promptless `new`, `status`, `settings show`,
  `name`, and `goal get/set/clear`, verifying `settings show` reports the
  configured model and effort and goal state round-trips correctly;
- uses a disposable working directory;
- avoids model work by default.

To include a real turn:

```bash
RUN_CODEX_TURN=1 \
CODEX_MODEL=gpt-6.1-sol \
CODEX_EFFORT=high \
CODEX_ENDPOINT=unix:///var/run/user/1000/codex.sock \
smoke/live_smoke.sh
```

The live turn sends a small prompt to the created thread and waits for the final
JSON response. This requires model access and may incur usage.

Set `RUN_ARCHIVE=1` to include `archive` and `unarchive`. Those commands are
covered by the mock smoke suite by default; the live app-server archive path can
be sensitive to local session-store state.
