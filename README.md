<div align="center">
  <img src="docs/assets/logo.png" width="96" height="96" alt="agent-wrapper pixel owl logo" />
  <h1>agent-wrapper</h1>
  <p><strong>Refine your prompt before you press Enter.</strong></p>
  <p>
    A local-first pre-send prompt enhancer for terminal AI agents.<br />
    Turn a rough draft into 1–9 structured prompt candidates, review them, and
    send only the one you choose.
  </p>

  <p>
    <a href="https://github.com/jdchoo1/agent-wrapper/actions/workflows/ci.yml"><img src="https://github.com/jdchoo1/agent-wrapper/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
    <a href="https://jdchoo1.github.io/agent-wrapper/"><img src="https://img.shields.io/badge/website-live-b05e20.svg" alt="Website" /></a>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.1.0-blue.svg" alt="Version 0.1.0" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="Apache-2.0 license" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.82%2B-orange.svg" alt="Rust 1.82+" /></a>
    <a href="#platform-support"><img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="macOS, Windows and Linux" /></a>
    <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-brightgreen.svg" alt="Pull requests welcome" /></a>
  </p>

  <p><strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="https://jdchoo1.github.io/agent-wrapper/">Website</a></p>
</div>

---

<p align="center">
  <a href="https://jdchoo1.github.io/agent-wrapper/">
    <img src="docs/assets/demo.en.gif" width="900" alt="Demo: a draft typed in Claude Code through aw is turned into structured candidates in agent-wrapper; the chosen candidate fills the terminal input but is not sent." />
  </a>
  <br />
  <sub>Illustrative demo of the <code>aw</code> flow; the app screenshots are real.</sub>
</p>

![agent-wrapper desktop app (English) showing structured prompt candidates for a rate limiter request](docs/assets/screenshot-picker.en.png)

## Why agent-wrapper?

Most prompt helpers add another chat window, another account, or another place
to paste your work. agent-wrapper stays out of the way until you press the global
hotkey. It works with the agent you already use, keeps the decision in your
hands, and never sends a prompt for you.

- **Pre-send, not post-hoc.** Improve the prompt before the agent sees it.
- **Local-first.** Use Ollama locally, or any OpenAI-compatible provider you
  trust. API keys stay in a local `0600` config file.
- **Agent-agnostic.** The optional `aw` wrapper works at the terminal layer, so
  Claude Code, OpenCode, pi and other TUIs do not each need a custom plugin.
- **Always reviewable.** Candidates are shown side by side. Choose one, inject
  it into the terminal or copy it to the clipboard, then press Enter yourself.

## Features

- **1–9 prompt candidates** with distinct strategies for development, image
  generation, or general prompts.
- **Terminal-aware workflow** via `aw`: read the current input line and fill the
  selected candidate back into the agent input without sending.
- **Clipboard fallback** that works with any app, including GUI agents and chat
  interfaces.
- **Ollama and OpenAI-compatible providers**, with model discovery, an optional
  API key, and URL normalization.
- **Context association** from Claude Code transcripts plus project/git state,
  with a privacy switch and an in-app view of the exact context sent.
- **Autosaving settings**, a global hotkey recorder, tray residency, optional
  autostart, progress state, system notifications, and direct cancellation of
  in-flight generation.
- **Bilingual interface** — switch the app and tray menu between 中文 and
  English; the choice is saved automatically.
- **Optional idle enhancement** — generate candidates automatically after a
  typing pause. It is off by default.
- **Rust + Tauri + React** with a small local footprint and no telemetry.

## How it works

```text
Terminal flow (optional)
  aw claude → type a draft → global hotkey → agent-wrapper
  → 1–9 candidates → choose one → candidate fills the agent input
  → you review and press Enter

Clipboard flow
  copy a draft → global hotkey → agent-wrapper → choose one
  → candidate copied to clipboard → paste and press Enter
```

No Enter hijacking. No automatic sending. No process injection.

## Case study: from a sentence to a LangGPT prompt

A rough draft typed through `aw` becomes a reviewable specification. This is a
real generation with `qwen3.5:9b` at temperature `0.7` (candidate count: 3); the
[full case gallery](https://jdchoo1.github.io/agent-wrapper/cases.html) includes
development, e-commerce image, and general-writing examples.

**Before** — typed in the terminal:

> Add rate limiting to the login endpoint, don't hurt normal users, and add tests.

**After** — one generated candidate, excerpted:

```markdown
# Role: QA & Security Specialist

## Goal
- Outcome: A complete specification and implementation plan for login rate limiting that rigorously defines error states, boundaries, and safety nets.
- Done Criteria: Error handling is explicit, edge cases are covered, rollback procedures are defined, and acceptance tests are passed.
- Non-Goals: Do not implement business logic changes unrelated to security limits.

## Rules
1. Must define specific HTTP response codes or error messages when limits are hit.
2. Must handle edge cases: e.g., what if the limit counter fails? What about first-time users?
3. Do not assume a single limit value; use `{RATE_LIMIT_VALUE}`.
4. Must include a rollback mechanism description in case the new limiter causes system-wide issues.
```

The exact limits, storage layer, and response contract are still human
decisions. The app only made the missing pieces visible.

→ [Full case with the verbatim output](docs/CASES.md) ·
[Prompt craft guides](https://jdchoo1.github.io/agent-wrapper/guides.html)

## Supported agents

| Agent | Launch | Input capture | Context |
| --- | --- | --- | --- |
| Claude Code | `aw claude` | Standard terminal line editing | Matching transcript + project state |
| OpenCode | `aw opencode` | Standard terminal line editing | Project state; adapter planned |
| pi / oh-my-pi | `aw pi` / `aw <oh-my-pi command>` | Standard terminal line editing | Project state; adapter planned |
| Hermes | `aw hermes` | Standard terminal line editing | Project state; adapter planned |
| Any GUI or CLI app | clipboard hotkey | Clipboard | Draft only |

The terminal layer is deliberately generic. If an agent's input widget does not
support safe clearing/pasting, agent-wrapper copies the candidate to the
clipboard instead of risking a bad edit. See
[docs/USAGE.md](docs/USAGE.md#terminal-integration-aw) for details.

## Quick start

### 1. Install the app

Prebuilt installers are attached to version tags on
[GitHub Releases](https://github.com/jdchoo1/agent-wrapper/releases). If no build
is published for your platform yet, build from source using the commands below.

macOS builds are currently unsigned and unnotarized. If Gatekeeper blocks the
first launch, use **System Settings → Privacy & Security → Open Anyway**, or
build from source.

### 2. Configure a model

Open **Settings → Model configuration**:

- **Ollama:** keep the default `http://localhost:11434`, then press
  **Fetch model list** and choose a model.
- **OpenAI-compatible:** set the base URL, model name, and API key. The URL is
  normalized to include `/v1` when omitted.

The default config lives at `~/.agent-wrapper/config.toml`. Settings save
automatically. Switch the app and tray menu between 中文 and English under
**Settings → Enhancement settings → Language**. **Settings → Maintenance →
Clear cache** removes local history/cache and resets the configuration file.

Upgrading from the old project name? Existing `~/.prompt-filter` data is
migrated to `~/.agent-wrapper` on first launch, and legacy `PROMPT_FILTER_*`
environment variables are still honored.

### 3. Use it

**Terminal workflow (recommended):**

```bash
# From a source checkout:
cargo install --path wrapper

# Or download aw-<target> from Releases, rename it to aw (aw.exe on Windows), and put it on PATH, then:
aw claude        # or aw opencode / aw pi / aw hermes
```

Type your draft in the agent, press the configured global hotkey, and choose a
candidate. The candidate is filled into the agent input; press Enter when you
are ready.

**Clipboard workflow:**

Copy a draft, press the same global hotkey, choose a candidate, and paste it
into the target app.

### Build from source

Requirements: Rust stable 1.82+, Node 24, pnpm 12.18+.

```bash
git clone https://github.com/jdchoo1/agent-wrapper.git
cd agent-wrapper
./scripts/build-app.sh
```

The app bundle is under `app/src-tauri/target/release/bundle`; the wrapper is
`target/release/aw`. For development, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Configuration

```toml
[model]
provider = "ollama"   # ollama | openai
endpoint = "http://localhost:11434"
model = "qwen3:8b"
api_key = ""
timeout_secs = 120
temperature = 0.7

[general]
candidate_count = 3
mode = "dev"        # dev | image | general
auto_start = true
include_agent_context = true
language = "en"     # zh | en
auto_idle = false   # generate candidates after a typing pause

[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
```

The full provider matrix, terminal wrapper options, fallback behavior and
privacy notes are in [docs/USAGE.md](docs/USAGE.md).

<p align="center">
  <img src="docs/assets/screenshot-settings.en.png" width="820" alt="agent-wrapper settings (English): model provider, candidate count, default mode, language, global hotkey, agent context, autostart, automatic enhancement and cache maintenance" />
</p>

## Context and privacy

- With `aw`, the current draft is sent to your configured model only when you
  trigger enhancement.
- **Context association** adds recent conversation text and git state. Claude
  Code gets its matching transcript; other agents currently get project-level
  context. After each generation the app shows the exact context that was sent
  to the model.
- Context is optional. Disable it before using an external provider if your code
  or conversation must not leave the machine.
- API keys stay in a local `0600` config file, are never logged, and are never
  included in the agent context sent to a model.
- The `aw` bridge listens only on `127.0.0.1` and uses a private session token.

## Platform support

| Platform | App | `aw` wrapper | Notes |
| --- | --- | --- | --- |
| macOS (Apple Silicon) | Yes | Yes | Builds are unsigned and unnotarized |
| Linux (x86_64) | Yes | Yes | Tauri/WebKitGTK dependencies required |
| Windows (x86_64) | Yes | Yes | ConPTY; agent-specific input behavior still needs testing |

## Documentation

- [Website](https://jdchoo1.github.io/agent-wrapper/) — live demo, case gallery,
  guides and contribution entry points.
- [Case gallery](docs/CASES.md) — three real before/after cases in LangGPT
  structure.
- [Prompt craft guides](https://jdchoo1.github.io/agent-wrapper/guides.html) —
  prompt gaps, code acceptance, image templates, model comparison, local-model
  reliability, and a real end-to-end walkthrough.
- [Content calendar](docs/CONTENT.md) — what we publish next and how to propose
  a topic.
- [Usage guide](docs/USAGE.md) — install, providers, terminal integration,
  privacy, and fallback behavior.
- [Architecture](docs/ARCHITECTURE.md) — model providers, prompt assembly,
  terminal session bridge, and deliberate non-goals.
- [Troubleshooting](docs/TROUBLESHOOTING.md) — Ollama, provider, hotkey and
  terminal-wrapper problems.
- [Roadmap](ROADMAP.md) — planned work and non-goals.
- [Changelog](CHANGELOG.md) — release history.
- [Contributing](CONTRIBUTING.md) — development setup and pull request process.
- [Code of Conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md) ·
  [Support](SUPPORT.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)
- [Repository SEO and GitHub settings](docs/GITHUB_SETTINGS.md) (maintainers)

## FAQ

**Does agent-wrapper send prompts automatically?**
No. It returns control to you after filling the input or clipboard. You press
Enter.

**Do I need the `aw` wrapper?**
No. Clipboard mode works everywhere. `aw` is required only for reading the
current terminal input and filling a candidate back into it.

**Why not just a Claude Code hook?**
`UserPromptSubmit` hooks can add context or block a prompt, but cannot replace
the user's prompt text. `aw` handles the terminal input layer generically and
works across agents.

**Does it work without Ollama?**
Yes. Any OpenAI-compatible chat-completions endpoint can be used.

**Is my code sent to the cloud?**
Only to the provider you configure. Local Ollama stays local. Agent context is
optional and can be disabled.

**Why is the macOS app not notarized?**
Signing and notarization require an Apple Developer account. They are on the
[roadmap](ROADMAP.md); build from source if you prefer.

## Contributing

Contributions are welcome, especially real-agent compatibility reports and
context adapters. Start with [CONTRIBUTING.md](CONTRIBUTING.md), and follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

Looking for a first task? The [starter tasks](CONTRIBUTING.md#starter-tasks)
include an industry prompt template, an Ollama / LM Studio recipe, a shortcut
fix, a demo, a README translation, and a test case. We acknowledge new issues
and pull requests within 3 business days, credit merged work in the release
notes, and list contributors in [CONTRIBUTORS.md](CONTRIBUTORS.md).

If agent-wrapper saves you time, a star helps other agent users find it.

## License

[Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for copyright and
third-party attribution.

## Acknowledgments

- Structured prompt layouts in `core/templates/langgpt_dev.md` and
  `langgpt_image.md` are adapted from
  [LangGPT](https://github.com/langgptai/LangGPT) by Yunzhong Jiangshu
  (云中江树), licensed under Apache-2.0. See
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- The meta-prompt and candidate parser are original to this project.
- Thanks to the maintainers of Ollama, Tauri, React, and the agent tools that
  make local-first workflows possible.
