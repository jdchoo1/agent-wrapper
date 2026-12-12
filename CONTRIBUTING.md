# Contributing to agent-wrapper

Thanks for taking the time to contribute. Bug reports, documentation fixes,
agent compatibility reports, and focused pull requests are all welcome.

By participating, you agree to follow our
[Code of Conduct](CODE_OF_CONDUCT.md). For security issues, follow
[SECURITY.md](SECURITY.md) instead of opening a public issue.

## Ways to contribute

- Report a reproducible bug with an [issue](https://github.com/jdchoo1/agent-wrapper/issues/new?template=bug_report.yml).
- Request a feature with the [feature template](https://github.com/jdchoo1/agent-wrapper/issues/new?template=feature_request.yml).
- Test prompt injection with a new terminal agent and report the results.
- Improve docs, screenshots, or translations.
- Add a context adapter for an agent with a stable transcript/plugin API.
- Fix bugs or improve the parser, UI, and tests.
- Write a guide, record a demo, or translate the README.

## Starter tasks

These are intentionally small, scoped, and useful. Pick one, comment that you are
taking it, and open a focused pull request. If an issue is not listed yet, open a
[starter task proposal](https://github.com/jdchoo1/agent-wrapper/issues/new?template=task.yml)
and a maintainer will label it.

| Task | Good labels | First step |
| --- | --- | --- |
| Add an industry prompt template (legal, healthcare, finance, education, etc.) | `good first issue`, `enhancement` | Read `core/templates/`, add a template with a clear structure and one worked example, then wire it into a mode or the docs. |
| Add an Ollama / LM Studio configuration recipe | `good first issue`, `documentation` | Test a real endpoint, document the model, base URL, context length, and any caveats in `docs/USAGE.md` or a new provider note. |
| Fix or improve a system shortcut | `good first issue`, `bug` | Reproduce the shortcut issue on your OS, describe the expected behavior, and add the smallest fix plus a test where possible. |
| Write a demo or case study | `good first issue`, `documentation` | Record a short GIF or write a before/after case using `aw`. Add it to `docs/CASES.md` and the website case gallery. |
| Translate the README or a guide | `good first issue`, `documentation` | Keep the structure and commands identical; link the translated page from the language switcher. |
| Add a test case | `good first issue`, `rust` or `javascript` | Find a parser, session, hotkey, or UI edge case that is not covered; add the smallest failing test first. |

Browse the current
[good first issues](https://github.com/jdchoo1/agent-wrapper/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)
or the [content calendar](docs/CONTENT.md) for writing topics. Small
documentation and test PRs are explicitly welcome; they are not second-class
contributions.

Maintainers: the issue list is seeded from
[`.github/community-tasks.json`](.github/community-tasks.json) by the
[`Seed starter tasks`](.github/workflows/seed-tasks.yml) workflow. Pushing a
change to that file creates any missing issues; existing titles are skipped.

### Claiming a task

1. Comment on the issue with your intended approach and rough timeline.
2. Fork the repository and branch from `dev`.
3. Keep the pull request focused on that task.
4. Link the issue in the pull request and include a release-note line.
5. If you get stuck, comment with the specific blocker instead of abandoning it
   silently. A maintainer can narrow the scope or take over the remaining part.

## Maintainer promise

We aim to make contributing predictable:

- Acknowledge new issues and pull requests within **3 business days**.
- Give a first review or a clear next step within **7 business days** for
  focused pull requests.
- Say no explicitly when a change is out of scope, and explain why.
- Never require a contributor to chase a review for weeks. If the maintainer is
  unavailable, the issue stays open with a status comment.
- Credit every merged contribution in the release notes and in
  [CONTRIBUTORS.md](CONTRIBUTORS.md). First-time contributors get a short
  "welcome" note in the pull request and a thank-you in the next release.

These are targets, not a legal SLA. If a response is late, a polite ping on the
issue is welcome.

## Recognition

- **CONTRIBUTORS.md** lists everyone who has contributed code, docs, design,
  translations, or reproducible compatibility reports. Add yourself in your
  first pull request, or ask a maintainer to add you.
- **Release notes** include a contributor thank-you section. GitHub's generated
  notes also list new contributors automatically; we keep that section.
- **Case studies and guides** credit the author and link to the pull request.
- **No contribution is too small.** A corrected command, a failing test, or a
  clear bug report is a real contribution.

## Content contributions

The website and `docs/` are part of the product. We publish short, practical
pieces around the questions users actually ask:

- the common missing pieces in colloquial prompts;
- code-task acceptance checklists;
- e-commerce image prompt templates (subject, composition, light, negatives);
- fair comparisons of 3B / 7B / 9B models;
- how local models can avoid inventing requirements;
- real before/after cases from a vague request to delivery.

See [docs/CONTENT.md](docs/CONTENT.md) for the current calendar, formats, and
how to propose a topic. Content PRs follow the same review path as code.

## Development setup

Requirements:

- Rust stable 1.82+
- Node.js 24 and pnpm 12.18+
- A local [Ollama](https://ollama.com/) instance or any OpenAI-compatible API
- Linux only: the Tauri system dependencies listed in the
  [release workflow](.github/workflows/release.yml)

Clone and run:

```bash
git clone https://github.com/jdchoo1/agent-wrapper.git
cd agent-wrapper

# terminal wrapper + core checks
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# desktop app
cd app
pnpm install --frozen-lockfile
pnpm tauri dev
```

Build the terminal wrapper:

```bash
cargo build --release -p agent-wrapper
./target/release/aw --help
```

Run the full local gate before opening a pull request:

```bash
scripts/smoke-test.sh
```

It runs formatting, clippy, Rust tests for both workspaces, and the frontend
build. If you touched only documentation, say so in the pull request.

## Project layout

```text
core/            Rust enhancement engine, model client, config and parsing
wrapper/         Optional `aw` terminal PTY wrapper and session bridge
app/             Tauri 2 + React + TypeScript desktop app
docs/            Usage, architecture, website, guides and maintainer docs
config/          Example configuration
scripts/         Build, test, icon, demo and site helpers
```

## Pull requests

- Branch from `dev` unless a maintainer asks otherwise.
- Keep a pull request focused on one problem.
- Use a conventional commit-style title (`feat:`, `fix:`, `docs:`, `test:`).
- Add or update tests for behavior changes.
- Update relevant docs and the changelog for user-visible changes.
- Include a screenshot or short recording for UI changes.
- Add a one-line release note and, for first-time contributors, add yourself to
  `CONTRIBUTORS.md`.
- Never commit API keys, tokens, local config, transcripts, or private prompts.
- Confirm `scripts/smoke-test.sh` passes, or explain what you could not run.

Small fixes can go directly to a pull request. For large architectural changes,
open an issue first so the approach can be discussed before implementation.

## Adding an agent

The terminal wrapper is intentionally agent-agnostic: it forwards PTY bytes,
mirrors ordinary line editing, and registers a local session. You normally do
not need a new input integration to make an agent work.

For context support, add an adapter only when the agent exposes a stable source
such as a transcript file, plugin hook, or server API. Keep the adapter:

- read-only;
- bounded (recent turns and a character budget);
- free of credentials and tool-result noise;
- optional, with project/git context as the fallback.

Please include the agent version, operating system, and a manual test transcript
in the pull request. Do not include real secrets from your transcript.

## Code style

- Rust: `cargo fmt`, clippy with warnings denied, and unit tests for parsing,
  config, cancellation and integration logic.
- TypeScript/React: strict TypeScript, existing Tailwind component patterns, and
  keyboard-accessible controls.
- Documentation: concise English or Chinese, descriptive headings, and links to
  the relevant source file.
- Keep comments for non-obvious constraints, not for restating code.

## License

By contributing, you agree that your contribution is licensed under the
repository's Apache-2.0 license. Do not add code or assets that cannot be
distributed under compatible terms. LangGPT-derived templates are also
Apache-2.0; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
