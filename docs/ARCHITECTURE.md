# Architecture

This document describes the main components, data flow and deliberate
constraints of agent-wrapper. For installation and usage, see
[USAGE.md](USAGE.md).

## Product

A local-first pre-send prompt enhancer for terminal AI agents such as Claude
Code, OpenCode, pi, oh-my-pi and Hermes, with a clipboard fallback for any app.

```text
terminal: aw <agent> -> draft -> global hotkey -> providers -> N candidates
         -> inject chosen candidate into the agent input -> user presses Enter
clipboard: draft -> global hotkey -> providers -> N candidates -> clipboard
         -> paste -> user presses Enter
```

No process injection and no auto-send. The optional `aw` wrapper only mirrors
terminal input and injects a chosen candidate when the user presses the global
hotkey; it never intercepts Enter.

## Model providers

`core/src/config.rs` stores a provider-agnostic `[model]` section:

- `provider = "ollama"`: local/self-hosted Ollama. The native `/api/chat` API is
  used by default; an endpoint ending in `/v1` uses the OpenAI-compatible API.
  Local model discovery and chat-model auto-selection are available.
- `provider = "openai"`: any OpenAI-compatible external provider. Requests go to
  `<base>/chat/completions` with an optional `Authorization: Bearer` key; the
  base URL is normalized to include `/v1` when omitted.

Legacy `[ollama]` sections are migrated to `[model]` on load. API keys are
stored in the local config file, which is written with `0600` permissions on
Unix. External providers are not probed at startup; the settings page provides
an explicit connection test.

## Terminal integration

`agent-wrapper/` ships an optional `aw` binary. It spawns any interactive terminal
agent inside a PTY and forwards bytes unchanged in both directions. It is not a
Claude-specific integration: draft capture is based on ordinary line editing and
the same binary works for OpenCode, pi and other agent TUIs.

- A dedicated server binds to `127.0.0.1` with a random token and writes a
  private session record under `~/.agent-wrapper/sessions/`.
- The app's existing global hotkey asks the most recently active session for
  its draft. If no recent session (or the input mirror is unreliable), it falls
  back to the clipboard.
- Selecting a candidate sends it back through the session bridge. The wrapper
  clears the line with `Ctrl+U` and injects the text; it never sends Enter.
- Input mirroring is deliberately conservative. Cursor movement, unknown
  escape sequences and pasting into a non-empty line mark the draft
  unavailable. Multiline injection is only attempted when the agent enabled
  bracketed paste.
- Context adapters are separate from input capture. Every session contributes
  cwd, git branch and status. Claude sessions additionally contribute the tail
  of the matching transcript; the wrapper adds `--session-id` when safe to make
  that mapping exact. Other agents can add adapters without changing the
  terminal layer.
- Context can be disabled in Settings. It is local metadata plus recent text;
  API keys and credentials are never included.

## Prompt assembly

`core/src/meta_prompt.rs` combines:

1. **Meta-prompt** (`core/templates/meta_prompt.md`): independently written
   refinement rules (preserve intent, no invented requirements, complete the
   goal/constraints/deliverables/acceptance criteria).
2. **LangGPT structure** (`core/templates/langgpt_dev.md`): Role / Profile /
   Goal / Skills / Rules / Workflow / Output.
3. **Image structure** (`core/templates/langgpt_image.md`): Subject / Scene /
   Style / Composition / Lighting / Materials / Text / Layout / Aspect Ratio /
   Negative Prompt.
4. **Mode-specific candidate guidance**: different emphases for development,
   e-commerce image generation and general prompts.

The primary output format is delimiter-based, which local models follow more
reliably than escaped JSON:

```text
@@CANDIDATE@@ <label>
<complete prompt>
@@CANDIDATE@@ <label>
<complete prompt>
@@END@@
```

`core/src/enhance.rs` also accepts fenced/plain JSON, recovers repeated
`label`/`content` keys inside one malformed object, and falls back to a
numbered-text format.

## App

- Tauri 2 + React + Tailwind.
- Shell layout: a 56px icon rail, a 56px title bar, four status cards, tabbed
  prompt modes and card-based content/settings.
- Global shortcut first looks for a recently active `aw` session, otherwise
  reads the clipboard, shows the main window and emits `quick-enhance` with
  the draft source.
- The picker calls `enhance_draft` with the session id; the backend attaches
  project/agent context when enabled.
- Number keys / arrows / Enter select a candidate. For a terminal session the
  candidate is injected into the agent input without sending; otherwise it is
  written to the clipboard. The window hides after either action.
- The settings page records a hotkey by listening for `keydown`; the existing
  global shortcut is temporarily unregistered so pressing it cannot trigger a
  quick-enhance while recording.
- Enhancement commands are async and issue a cancellable HTTP request with
  `reqwest`; context collection runs through `spawn_blocking`. The picker shows
  elapsed time and an activity state, and can abort the request immediately.
  Cancelled results are ignored and produce no notification; successful or
  failed generations still fire one.
- Tray icon keeps the app and hotkey alive after closing the window.
- Autostart is optional (production builds).

## Deliberate non-goals

- Hijacking Enter in arbitrary apps.
- Requiring a terminal wrapper. `aw` is optional; plain clipboard usage keeps
  working for any app and agent.
- Intercepting or rewriting agent-internal protocols.
- MCP/CLI surfaces.
- Provider-specific SDKs, OS keychain storage, evaluation pipelines or variable
  workspaces.

## Licenses

- The entire project (original code, templates and documentation): Apache-2.0.
  See `LICENSE` and `NOTICE`.
- LangGPT-derived structures are also Apache-2.0, see
  `core/templates/LICENSE-APACHE-2.0` and `core/templates/NOTICE.md` for
  attribution.
- The meta-prompt is original and contains no copied AGPL-3.0 text.
