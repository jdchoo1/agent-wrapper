#!/usr/bin/env bash
set -euo pipefail

# Apply the repository description and topics used by GitHub search.
# Requires an authenticated `gh` CLI and permission to edit the repository.
# The social preview and Discussions toggle are intentionally manual.

REPO="${1:-jdchoo1/agent-wrapper}"
DESCRIPTION="Local-first pre-send prompt enhancer for terminal AI agents. Generate 1–9 structured prompt candidates with Ollama or any OpenAI-compatible model before sending to Claude Code, OpenCode, pi, Hermes, and other agents."

TOPICS=(
  prompt-engineering
  prompt-enhancement
  llm
  local-first
  ollama
  openai-compatible
  claude-code
  opencode
  ai-agents
  terminal
  developer-tools
  tauri
  rust
  react
  typescript
  macos
  windows
  linux
  hotkey
  clipboard
)

if ! command -v gh >/dev/null 2>&1; then
  echo "gh is not installed. Install it from https://cli.github.com/ and run 'gh auth login'." >&2
  exit 1
fi

gh repo edit "$REPO" --description "$DESCRIPTION"

for topic in "${TOPICS[@]}"; do
  gh repo edit "$REPO" --add-topic "$topic"
done

cat <<'EOF'
Description and topics updated.

Still manual:
  Settings → General → Social preview → upload docs/assets/social-preview.png
  Settings → General → Features → enable Discussions if desired
  Settings → Security → enable private vulnerability reporting
  Branches → protect main and dev
EOF
