# Troubleshooting

## The app cannot connect to Ollama

Check that Ollama is running and that the endpoint in Settings is correct:

```bash
ollama list
curl http://localhost:11434/api/tags
```

If Ollama runs on another machine, set the endpoint to its reachable address and
make sure the port is open only to trusted networks.

## "Model not installed"

Pull the model first, or select a model that exists:

```bash
ollama pull qwen3:8b
```

Use the **Fetch model list** button in Settings to see the models the endpoint
reports. Embedding models are filtered out.

## External provider returns 401, 404 or a connection error

- Confirm the Base URL is the API root, usually ending in `/v1`.
- Check the model name exactly.
- Re-enter the API key; it is stored locally and is not displayed again.
- Some providers do not implement `/models`; enter the model name manually.
- A 401 usually means authentication; a 404 can mean the wrong base path or a
  model that does not exist at that endpoint.

## The global hotkey does nothing

- Confirm the hotkey is enabled in Settings.
- Record it again; some combinations are reserved by the OS or another app.
- On macOS, check that agent-wrapper is allowed to use global shortcuts if the
  system asks.
- If a terminal session is active, remember that the hotkey reads the terminal
  draft before the clipboard. Use **Enhance clipboard** from the tray menu to
  force clipboard mode.

## `aw: command not found`

Install the wrapper and make sure Cargo's bin directory is on `PATH`:

```bash
cargo install --path agent-wrapper
echo "$HOME/.cargo/bin"
```

Alternatively use the absolute path to `target/release/aw`.

## Candidates are copied instead of inserted into the terminal

The wrapper falls back to the clipboard when it cannot safely rewrite the input
line, for example after:

- moving the cursor with arrow keys;
- pasting into a non-empty line;
- using a TUI feature that the input mirror does not understand;
- generating a multiline candidate while bracketed paste is disabled.

This is intentional. Copying is safer than injecting into the wrong position.
Report the agent, version, and reproduction steps if you want an input profile
for it.

## The wrong terminal draft is used

Each `aw` session registers separately. The app chooses the session with the
most recent input. Exit old `aw` sessions, or close the terminal panes you are
not using. The session directory is `~/.agent-wrapper/sessions`.

## macOS says the app is damaged or from an unidentified developer

Current builds are unsigned and unnotarized. Use **System Settings → Privacy &
Security → Open Anyway**, or build from source. Do not disable Gatekeeper
globally.

## The app does not start on Linux

Tauri requires WebKitGTK and related system packages. Install the dependencies
listed in `.github/workflows/release.yml` for your distribution, then rebuild.

## Generation is slow

Candidate quality and speed depend on the model and hardware. A 7B–9B local model
is a practical default. If the app shows a long generation, use **Stop
generation**, choose a smaller model, or use a faster provider.

## I need a clean reset

The app stores configuration and private session records in
`~/.agent-wrapper/`. Back up `config.toml` before deleting anything. Removing the
directory resets settings and clears active-session discovery; it does not
affect your agents or transcripts.

## How to report a bug

Use the [bug report template](https://github.com/jdchoo1/agent-wrapper/issues/new?template=bug_report.yml).
Include your OS, agent-wrapper version, provider type, agent/version (if using
`aw`), and a screenshot with secrets and private prompts removed.

For security issues, follow [SECURITY.md](../SECURITY.md), not a public issue.
