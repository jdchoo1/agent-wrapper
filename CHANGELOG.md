# Changelog

## 0.1.0

Initial prompt-filter implementation.

### Added

- Rust core with Ollama `/api/chat` and OpenAI-compatible `/v1/chat/completions`
  support, model discovery, context summarization, templates, candidate parsing,
  history, saved prompt library and LLM-as-judge evaluation.
- Terminal wrapper for Claude Code, Codex, DeepSeek CLI, Pi / Oh My Pi and Hermes:
  stdin interception, best-effort JSONL session reading, context summarization,
  candidate selector (`1..N`, `r`, `c`, `e`, `s`) and forwarding.
- `prompt-filter` CLI:
  `enhance`, `run`, `template`, `ollama`, `test`, `evaluate`, `save`, `library`,
  `history`, `config`.
- MCP stdio server with `prompt_filter_optimize`, `prompt_filter_test`,
  `prompt_filter_evaluate`, `prompt_filter_save`, `prompt_filter_library`,
  `prompt_filter_templates` and `prompt_filter_history`.
- Tauri + TypeScript GUI for configuration, template editing, candidate preview,
  history and saved prompts.
- Built-in default / rigorous / concise / delivery templates, user template
  overrides, history and library persistence under `~/.prompt-filter`.
- Unit tests, mock-Ollama end-to-end checks, CI workflow and smoke-test script.

### Known limitations

- Global hotkey registration and clipboard injection in the Tauri app are not
  wired yet; the preference is persisted for the next desktop milestone.
- Terminal wrappers with full-screen TUI agents may need the CLI bypass.
- Harness session parsing is best-effort and version-sensitive.
