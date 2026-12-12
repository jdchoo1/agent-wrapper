# Roadmap

This is a direction, not a promise. Priorities may change based on contributor
and user feedback. Open an issue with a concrete use case before starting a
large item.

## Now (0.3)

- [ ] Agent input profiles and safer injection for more TUI frameworks.
- [ ] Context adapters for OpenCode, pi, oh-my-pi, and Hermes where the agent
      exposes a stable transcript or plugin API.
- [ ] Ship `aw` inside the desktop installers and document PATH setup.
- [ ] Signed and notarized macOS builds.
- [ ] Linux and Windows manual compatibility matrix for the tested agents.
- [ ] More cancellation, parser and session-bridge tests.

## Next (0.4)

- [ ] Optional context summarization with a strict character/token budget.
- [ ] Provider presets for common OpenAI-compatible services.
- [ ] A session/source picker when several `aw` terminals are active.
- [ ] User-editable prompt templates and candidate labels.
- [ ] Import/export configuration without exposing API keys.

## Later

- [ ] Plugin-friendly context adapter interface.
- [ ] Team/remote Ollama profiles.
- [ ] Accessibility and localization polish.
- [ ] Automated UI smoke tests for the Tauri app.

## Non-goals

- Hijacking Enter or injecting into arbitrary GUI apps.
- Automatically sending prompts without user review.
- Bundling model weights.
- Building a closed, vendor-specific agent integration.
