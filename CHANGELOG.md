# Changelog

## 0.2.1

Relicensed under Apache-2.0 and refreshed the project site.

### Added

- A bilingual GitHub Pages site with a live demo, three real before/after
  LangGPT case studies, six prompt-craft guides, install instructions and
  contribution entry points: <https://jdchoo1.github.io/agent-wrapper/>.
- Looping English and Chinese demo GIFs in the README, showing the `aw` draft →
  candidates → fill-input flow without auto-sending.
- A contribution loop: six scoped starter tasks, maintainer response targets,
  contributor recognition in `CONTRIBUTORS.md`, a release/thanks checklist and a
  starter-task issue form.
- A content calendar and guides covering prompt gaps, code acceptance, e-commerce
  image templates, 3B/7B/9B comparison, local-model reliability, and a real
  end-to-end case.
- Added an in-app **Context used** panel that shows the exact session and
  project context sent to the model. The existing context toggle is now labelled
  **Context association**.
- Restored the **Clear cache** action in Settings. It removes local history,
  cached library/templates data and pending auto-enhancement requests, and
  resets `config.toml` to defaults.
- Optional automatic terminal enhancement via `aw`: **Enhance when idle**
  (`general.auto_idle`) generates candidates after a typing pause. It is off by
  default and never sends a prompt automatically.
- Bilingual Chinese/English interface: switch the app and tray menu language in
  Settings (`general.language`), with notifications following the same choice.
- Language-specific README screenshots: English assets for `README.md` and
  Chinese assets for `README.zh-CN.md`.
- Bilingual README with project screenshots, an English SEO landing page and a
  full Chinese guide.
- Open-source community files: contributing guide, code of conduct, security
  policy, support guide, roadmap and third-party notices.
- GitHub issue forms, pull request template, code owners, Dependabot config,
  release-note categories and dependency review in CI.
- Detailed usage, architecture, troubleshooting and repository settings docs.
- Per-platform release checksums and a dedicated `aw` artifact in every release.
- `docs/assets` screenshots, logo and social preview for the repository.

### Changed

- Relicensed the entire project from MIT to Apache-2.0. Added the full license text
  and a `NOTICE` file; Cargo/npm metadata, README badges, contribution terms,
  documentation and the site now reference Apache-2.0.
- Reworked the GitHub Pages landing page around a warm owl-inspired palette
  (cream paper, espresso ink, caramel and amber): a collage hero with floating
  terminal notes, a click-to-play demo poster, before/after case tiles, a
  ranking-style flow panel, guide and contribution tiles, install steps, an FAQ
  grid, a final CTA and a large footer watermark.
- Refreshed the English and Chinese README picker/settings screenshots and
  regenerated the demo GIFs on a clean paper background without the old dotted
  pattern.
- GitHub Pages now deploys from `main` only. The `github-pages` environment
  rejects `dev` deployments, so `dev` pushes build and test without attempting a
  production deploy.
- Renamed the project, desktop app, repository, package names and data
  directory to agent-wrapper. Existing `~/.prompt-filter` data is migrated to
  `~/.agent-wrapper` on first launch, and legacy `PROMPT_FILTER_*` environment
  variables remain supported.
- CI now checks the desktop app's formatting, clippy and tests on Linux in
  addition to the core and terminal-wrapper workspace.
- Repository metadata, keywords, package descriptions and application metadata
  are aligned for search and discoverability.

### Removed

- Removed the Enter auto-enhancement mode and its session protocol; idle
  enhancement remains available.

### Fixed

- Idle auto-enhancement now triggers once per distinct draft. Focus, mouse and
  terminal-response events no longer regenerate the same draft repeatedly.
- Idle auto-enhancement now pauses after a candidate is injected until the
  terminal input is cleared or sent, so appended text does not regenerate the
  combined draft.
- The draft panel now syncs live with the active terminal session, is read-only
  while connected, clears stale candidates when the terminal draft changes, and
  refuses to inject over a draft that was modified after generation.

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
- Generation can be stopped from the primary action or the progress panel. The
  in-flight request is aborted, stale results are ignored, and no completion
  notification is sent.
- Candidate count, default mode and the global hotkey share one compact
  settings row; context and startup switches are paired below it.
- Redesigned the desktop shell with a left icon rail, four status cards, mode
  tabs and card-based settings.
- The top-bar connection status is itself a retry control when offline; the
  separate refresh button was removed.
- New white-background pixel-art owl app icon, including a matching in-app
  logo and a reproducible icon generator script.
- Animated startup splash with the pixel owl, floating pixels and a loading
  progress bar, fading into the main window.
- Optional `agent-wrapper`, invoked as `aw`, for interactive agent TUIs. It
  registers a private local session, mirrors the current input line, and lets
  the app use that draft instead of the clipboard.
- Choosing a candidate for a terminal session injects it back into the agent
  input without sending; unsafe input states fall back to the clipboard.
- Agent context: project, git state and, for Claude Code, the matching recent
  transcript. Settings can disable context for external providers.
- The wrapper uses a generic terminal input layer, so OpenCode, pi and other
  TUIs do not need a dedicated input integration. Context adapters are optional
  and can be added per agent.

### Removed

- The original terminal wrapper, CLI and MCP server. A new optional
  `agent-wrapper` (`aw`) is described above.
- The prompt-optimizer AGPL port, evaluation pipeline, variable workspace,
  template management and history/library UI.
- Shell/MCP integrations that could slow down or interfere with agent TUIs.

## 0.1.0

Initial agent-wrapper prototype (wrapper, CLI, MCP server and Tauri editor).
