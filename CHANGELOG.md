# Changelog

## 0.2.0

Rebuilt as a minimal pre-send prompt enhancer.

### Added

- Global hotkey + clipboard flow: copy a draft, press the hotkey, get N
  model-generated candidates, pick one with number keys, paste it back and send
  manually.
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
- Provider-agnostic `[model]` configuration: local/self-hosted Ollama and
  external OpenAI-compatible providers with base URL, model and API key.
- Legacy `[ollama]` configuration migrates automatically. API keys are stored in
  the local config with `0600` permissions on Unix.
- The settings page fetches the provider model list; the list is merged into the
  model field as a dropdown, so fetching immediately offers direct selection.
  Embedding models are filtered out.
- Settings save automatically after every selection or input change, including
  edits still inside the debounce window when leaving the page. The separate
  save button was removed.
- The config-directory action now lives in the left rail next to Settings.
- Minimal Tauri picker with keyboard selection, tray residency and autostart.
- Global hotkey recorder: click the field and press the key combination instead
  of typing an accelerator string.
- Enhancement requests run off the UI thread; the picker shows elapsed time and
  an activity state, and a system notification is sent when generation finishes
  or fails.
- Redesigned the desktop shell with a left icon rail, four status cards, mode
  tabs and card-based settings.
- The top-bar connection status is itself a retry control when offline; the
  separate refresh button was removed.
- New white-background pixel-art owl app icon, including a matching in-app
  logo and a reproducible icon generator script.
- Animated startup splash with the pixel owl, floating pixels and a loading
  progress bar, fading into the main window.

### Removed

- Terminal wrapper, CLI and MCP server.
- The prompt-optimizer AGPL port, evaluation pipeline, variable workspace,
  template management and history/library UI.
- Shell/MCP integrations that could slow down or interfere with agent TUIs.

## 0.1.0

Initial prompt-filter prototype (wrapper, CLI, MCP server and Tauri editor).
