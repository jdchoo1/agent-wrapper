# Usage

agent-wrapper turns a rough draft into several structured prompt candidates
before the draft reaches an AI agent. There are two ways to use it:

1. **Terminal integration** with `aw`: read the current input line of a terminal
   agent and fill the selected candidate back into that input.
2. **Clipboard mode**: copy a draft, press the global hotkey, and choose a
   candidate to copy back to the clipboard.

The clipboard flow works with any application. The terminal flow requires
starting the agent through `aw`.

## Install

### Prebuilt app

Download the installer for your platform from
[GitHub Releases](https://github.com/jdchoo1/agent-wrapper/releases). The macOS
build is currently unsigned and unnotarized; see
[TROUBLESHOOTING.md](TROUBLESHOOTING.md).

### Build from source

Requirements: Rust stable 1.82+, Node 24, pnpm 12.18+.

```bash
git clone https://github.com/jdchoo1/agent-wrapper.git
cd agent-wrapper
./scripts/build-app.sh
```

The app bundle is under `app/src-tauri/target/release/bundle`, and the terminal
wrapper is `target/release/aw`.

For development:

```bash
cd app
pnpm install --frozen-lockfile
pnpm tauri dev
```

### Install the terminal wrapper

```bash
cargo install --path wrapper
aw --help
```

`aw` must be on `PATH` for the examples below. It is a separate binary from the
desktop app; install it with Cargo or download the per-platform `aw-<target>` binary from Releases,
rename it to `aw` (or `aw.exe`), and put it on `PATH`. The desktop app must be
running for the global hotkey and the local session bridge to work.

## Model configuration

The app supports two provider families:

- **Ollama** (local or self-hosted), using the native `/api/chat` API or its
  OpenAI-compatible `/v1` endpoint.
- **OpenAI-compatible** external providers, with a Base URL, model name and
  optional API key.

Open **Settings → Model configuration**, choose a provider, and use
**Fetch model list** to choose a model. Settings save automatically. A minimal
configuration file looks like:

```toml
[model]
provider = "ollama"   # ollama | openai
endpoint = "http://localhost:11434"
model = "qwen3:8b"
api_key = ""
timeout_secs = 120
temperature = 0.7

[general]
candidate_count = 3
mode = "dev"        # dev | image | general
auto_start = true
include_agent_context = true
language = "en"     # zh | en
auto_idle = false   # generate candidates after a typing pause

[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
```

The file lives at `~/.agent-wrapper/config.toml`. On Unix it is written with
`0600` permissions. The interface and tray menu can be switched between 中文
and English under **Settings → Enhancement settings → Language**; the choice is
saved as `general.language` (`zh` or `en`).

Upgrading from the old project name? Existing `~/.prompt-filter` data is
migrated to `~/.agent-wrapper` on first launch, and legacy `PROMPT_FILTER_*`
environment variables are still honored. API keys are stored locally, are not logged, and are never
included in the agent context sent to a model.

## Terminal integration (`aw`)

Start an interactive agent through the wrapper:

```bash
aw claude
aw opencode
aw pi
aw hermes
```

Then:

1. Type the draft in the agent's input box.
2. Press the global hotkey configured in agent-wrapper.
3. Choose a candidate.
4. The candidate is filled back into the agent input; it is **not sent**.
5. Review it and press Enter yourself.

The hotkey uses the most recently active `aw` session. If no recent session is
available, or the input mirror is not reliable, it falls back to the clipboard.

### Automatic enhancement

**Enhance when idle** (`general.auto_idle`) can trigger enhancement without the
hotkey. It requires the desktop app to be running and is disabled by default:
~2.5 seconds after typing stops, candidates are generated and shown. Enter is
never intercepted; if you send the draft first, the stale candidates are
discarded. Each distinct draft is enhanced only once — focus, mouse and terminal
response events do not re-trigger it, and you can edit the draft to trigger it
again. After a candidate is injected, idle enhancement pauses until the input is
cleared or sent, so appending to an injected candidate does not regenerate it.
It only acts on the current `aw` session and never sends a prompt automatically.

While a terminal session is active, the draft panel mirrors the terminal input
and is read-only — edit the draft in the terminal. If the terminal draft changes,
stale candidates are cleared, and a candidate is never injected over a draft that
no longer matches what was enhanced.

### What the wrapper can read

The wrapper mirrors ordinary line editing: printable text, Backspace, Ctrl+U,
Ctrl+W, Enter, and bracketed paste into an empty line. It marks the draft as
unreliable after cursor movement, unknown escape sequences, or a paste into a
non-empty line. In those cases the app falls back to the clipboard rather than
injecting the wrong text.

Multiline candidates are injected only when the agent enabled bracketed paste.
Otherwise the candidate is copied to the clipboard.

### Claude context

For Claude Code, `aw` adds a `--session-id` argument when it is safe to do so.
This lets agent-wrapper find the matching transcript and include recent turns in
the enhancement request. The wrapper leaves the command unchanged for
`--resume`, `--continue`, `--print`, and known subcommands.

Other agents currently receive project-level context: working directory, git
branch, latest commit and changed files. Additional context adapters can be
added without changing the terminal input layer.

### Multiple sessions

Each `aw` process registers a private session under
`~/.agent-wrapper/sessions/`. The app picks the session with the most recent
input. Close or exit old sessions if you want to avoid ambiguity. The session
directory is private (`0700`) and records are written with `0600` permissions.

## Clipboard mode

1. Write a draft anywhere.
2. Copy it.
3. Press the global hotkey.
4. Choose a candidate; it is copied back to the clipboard.
5. Paste it into the target input and send when ready.

The tray menu item **Enhance clipboard** always uses this flow and never reads a
terminal session.

## Candidate modes

| Mode | Focus |
| --- | --- |
| Development | Structured implementation prompts with verification and edge cases |
| Image | E-commerce/product image prompts with composition and lighting |
| General | General structured prompts, concise variants and detail completion |

Set the candidate count to 1–9 in Settings. The primary action becomes
**Stop generation** while a request is in flight; stopping aborts the HTTP
request and suppresses the completion notification.

## Privacy

- Clipboard content is sent to the configured model provider only when you
  trigger enhancement.
- With a terminal session, the current input or selected draft is sent.
- Context association is optional. When enabled, recent conversation text and
  git state can be sent to the provider. Disable **Context association** if that
  is not acceptable, especially with an external provider. The app shows the
  exact context sent to the model after each generation.
- API keys remain in the local config file and are not included in context.
- Session bridge tokens are local and bound to loopback only.

## Maintenance

**Settings → Maintenance → Clear cache** removes the local history file, the
old library/templates directories, pending automatic-enhancement requests and
`config.toml`. Model, hotkey and other settings return to their defaults, so
reconfigure the model after clearing. Active `aw` sessions are not affected.

For troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md).
