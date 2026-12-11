# prompt-filter implementation map

This document maps `docs/project-renovation.md` to the current codebase.

## Crates

| Spec area | Implementation |
| --- | --- |
| `core/ollama_client` | `core/src/ollama.rs` — native Ollama `/api/chat` and OpenAI-compatible `/v1/chat/completions`, `/api/tags` and `/v1/models` discovery; falls back to `message.thinking` / `reasoning_content` when a reasoning model leaves `content` empty |
| `core/context_engine` | `core/src/context.rs` — session summary via Ollama, token-budget fallback, empty-history handling |
| `core/template_store` | `core/src/templates.rs` — built-in default / rigorous / concise / delivery templates, user TOML templates, import/export, candidate save; user templates with a built-in id act as overrides and can be deleted to restore the built-in |
| `core/candidate_gen` | `core/src/generator.rs` + `core/src/candidates.rs` — template rendering, Ollama call, robust `[1]【label】：...` parsing, JSON fallback, dedupe |
| `terminal_wrapper/input_intercept` | `terminal_wrapper/src/wrapper.rs` — line-based stdin interception and agent forwarding |
| `terminal_wrapper/selector_ui` | `terminal_wrapper/src/selector.rs` — candidate list, `1..N`, `r`, `c`, `e`, `s` selection |
| `terminal_wrapper/harness_adapter` | `terminal_wrapper/src/harness.rs` — Claude Code / Codex / DeepSeek / Hermes / Pi JSONL discovery and parsing |
| `mcp_server` | `mcp_server/src/main.rs` — stdio JSON-RPC 2.0 MCP server with `prompt_filter_*` tools |
| `cli` | `cli/src/main.rs` — enhance / run / template / ollama / test / evaluate / save / library / history / config |
| `tauri_app` | `tauri_app/` — TypeScript + Vite UI, Tauri commands in `tauri_app/src-tauri/src/main.rs` |
| `config` | `core/src/config.rs` + `config/config.example.toml` |

## Closed-loop mapping

| Loop stage | Commands / tools |
| --- | --- |
| 优化 | `prompt-filter enhance`, `prompt-filter run`, `prompt_filter_optimize` MCP tool, Tauri “测试 / 增强” panel |
| 测试 | `prompt-filter test`, `prompt_filter_test` MCP tool |
| 评估 | `prompt-filter evaluate`, `prompt_filter_evaluate` MCP tool; `core/src/evaluation.rs` (LLM-as-judge, strict JSON with fallback) |
| 沉淀 | `prompt-filter save`, wrapper `s`, `prompt_filter_save` MCP tool, Tauri save button; data in `~/.prompt-filter/library` and `history.jsonl` |
| 复用 | `prompt-filter library use`, `prompt_filter_library` MCP tool, Tauri library panel; user templates in `~/.prompt-filter/templates` |

## Data flow

```text
raw input
  -> harness adapter (optional JSONL session)
  -> context engine (summarize only when over budget)
  -> template render ({{context_summary}}, {{raw_prompt}}, {{variant_count}})
  -> Ollama / OpenAI-compatible chat
  -> candidate parser
  -> selector / CLI output / MCP response
  -> history + optional library save
  -> forward selected text to the agent
```

## Deliberate boundaries

- **No cloud component.** All state lives under `~/.prompt-filter`; model calls go to the configured endpoint.
- **No model bundling.** prompt-filter never downloads or serves a model.
- **No system-level input hooks.** GUI/Web agents use the clipboard/hotkey fallback; the terminal wrapper only owns its child process stdin.
- **Best-effort harness parsing.** Session formats change. Unknown formats degrade to no-context enhancement rather than failing the wrapper.
- **Line-based terminal wrapper.** Full-screen TUIs may need the CLI bypass; the spec explicitly calls out this risk.

## Not yet complete

- Cross-platform global hotkey registration and clipboard injection in the Tauri app. The preference is persisted; wiring `tauri-plugin-global-shortcut` + clipboard write is the next desktop milestone.
- A dedicated “paste into Cursor/Pi” helper process. The CLI/library output can already be copied manually.
- Additional provider-native harness adapters (the current adapters are intentionally generic JSONL readers).
