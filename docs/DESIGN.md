# Design

## Product

A local-first pre-send prompt enhancer for Claude, Codex, dsh and other agents.

```text
draft -> global hotkey -> configured model provider -> N candidates -> pick one
-> clipboard -> paste -> user presses Enter
```

No process injection, no terminal wrapper, no auto-send.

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
- Global shortcut reads the clipboard, shows the main window and emits
  `quick-enhance`.
- The picker calls `enhance_draft`; number keys / arrows / Enter select a
  candidate; the selected candidate is written to the clipboard and the window
  hides so the user can paste back into the original input.
- The settings page records a hotkey by listening for `keydown`; the existing
  global shortcut is temporarily unregistered so pressing it cannot trigger a
  quick-enhance while recording.
- Enhancement commands are async and run the blocking model request through
  `spawn_blocking`; the picker shows elapsed time and an activity state, and a
  system notification fires when generation finishes or fails.
- Tray icon keeps the app and hotkey alive after closing the window.
- Autostart is optional (production builds).

## Deliberate non-goals

- Hijacking Enter in arbitrary apps.
- Terminal PTY interception / wrappers.
- MCP/CLI surfaces.
- Provider-specific SDKs, OS keychain storage, evaluation pipelines or variable
  workspaces.

## Licenses

- Main code: MIT.
- LangGPT-derived structures: Apache-2.0, see
  `core/templates/LICENSE-APACHE-2.0` and `core/templates/NOTICE.md`.
- The meta-prompt is original and contains no copied AGPL-3.0 text.
