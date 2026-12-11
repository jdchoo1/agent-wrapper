# Changelog

## 0.2.0

Rebuilt as a minimal pre-send prompt enhancer.

### Added

- Global hotkey + clipboard flow: copy a draft, press the hotkey, get N local
  candidates, pick one with number keys, paste it back and send manually.
- Meta-prompt that preserves intent, constraints and variable placeholders
  without inventing requirements.
- LangGPT-style output structures for development, e-commerce image prompts and
  general prompts.
- Three candidate modes with distinct emphases; candidate count configurable
  from 1 to 9.
- Robust candidate parsing for local models: delimiter format, JSON repair and
  numbered-text fallback.
- Automatic chat-model selection from local Ollama models (embedding models are
  skipped).
- Minimal Tauri picker with keyboard selection, tray residency and autostart.
- Global hotkey recorder: click the field and press the key combination instead
  of typing an accelerator string.

### Removed

- Terminal wrapper, CLI and MCP server.
- The prompt-optimizer AGPL port, evaluation pipeline, variable workspace,
  template management and history/library UI.
- Shell/MCP integrations that could slow down or interfere with agent TUIs.

## 0.1.0

Initial prompt-filter prototype (wrapper, CLI, MCP server and Tauri editor).
