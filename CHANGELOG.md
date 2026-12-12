# Changelog

## 0.1.0

First release of the new version line.

### Added

- Local-first pre-send prompt enhancer for terminal AI agents. Generate 1–9
  structured LangGPT candidates with Ollama or any OpenAI-compatible provider
  before sending to Claude Code, OpenCode, pi, Hermes and other agents.
- Optional `aw` wrapper for interactive TUIs. It mirrors the current input
  line, treats the terminal draft as the source of truth, and injects a chosen
  candidate without sending it.
- Session and project context, including git state and recent Claude Code
  transcripts, shown before generation and configurable in Settings.
- Bilingual Chinese/English app, tray menu and notifications.
- Automatic idle enhancement after a typing pause. It is off by default and
  never sends a prompt automatically.
- Desktop app with tray residency, a global hotkey, notifications, candidate
  count (1–9), three candidate modes and a stop control.
- Apache-2.0 licensing with a `NOTICE` file and license resources in desktop
  bundles.
- Bilingual project site with real before/after cases, guides and contribution
  entry points.

### Changed

- Redesigned the project site around a workbench layout: a split hero with a
  live session mock, demo tape, signal path, before/after diff, case ledger,
  guide index, quickstart, contribution queue and accordion FAQ. The case and
  guide pages share the new article chrome and responsive navigation.
