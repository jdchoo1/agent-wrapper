# Design

## Product

A local pre-send prompt enhancer for Claude, Codex, dsh and other agents.

```text
draft -> global hotkey -> local Ollama -> N candidates -> pick one
-> clipboard -> paste -> user presses Enter
```

No process injection, no terminal wrapper, no auto-send.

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
- Global shortcut reads the clipboard, shows the main window and emits
  `quick-enhance`.
- The picker calls `enhance_draft`; number keys / arrows / Enter select a
  candidate; the selected candidate is written to the clipboard and the window
  hides so the user can paste back into the original input.
- The settings page records a hotkey by listening for `keydown`; the existing
  global shortcut is temporarily unregistered so pressing it cannot trigger a
  quick-enhance while recording.
- Tray icon keeps the app and hotkey alive after closing the window.
- Autostart is optional (production builds).

## Deliberate non-goals

- Hijacking Enter in arbitrary apps.
- Terminal PTY interception / wrappers.
- MCP/CLI surfaces.
- Multi-provider model management, evaluation pipelines or variable workspaces.

## Licenses

- Main code: MIT.
- LangGPT-derived structures: Apache-2.0, see
  `core/templates/LICENSE-APACHE-2.0` and `core/templates/NOTICE.md`.
- The meta-prompt is original and contains no copied AGPL-3.0 text.
