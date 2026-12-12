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
agent-wrapper/   Optional `aw` terminal PTY wrapper and session bridge
app/             Tauri 2 + React + TypeScript desktop app
docs/            Usage, architecture, troubleshooting and maintainer docs
config/          Example configuration
scripts/         Build, test and icon generation helpers
```

## Pull requests

- Branch from `dev` unless a maintainer asks otherwise.
- Keep a pull request focused on one problem.
- Use a conventional commit-style title (`feat:`, `fix:`, `docs:`, `test:`).
- Add or update tests for behavior changes.
- Update relevant docs and the changelog for user-visible changes.
- Include a screenshot or short recording for UI changes.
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
repository's MIT license. Do not add code or assets that cannot be distributed
under compatible terms. LangGPT-derived templates are Apache-2.0; see
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
