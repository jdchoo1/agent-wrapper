# GitHub repository settings for discoverability

GitHub search and Google use the repository description, topics, README, and
release notes. Configure the About panel and social preview once after changing
the project description.

## About panel

**Description** (copy this):

```text
Local-first pre-send prompt enhancer for terminal AI agents. Generate 1–9 structured prompt candidates with Ollama or any OpenAI-compatible model before sending to Claude Code, OpenCode, pi, Hermes, and other agents.
```

**Topics**:

```text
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
```

GitHub allows up to 20 topics. Keep the most specific ones first. Do not add
irrelevant trending topics; that hurts trust and search quality.

**Homepage**: `https://jdchoo1.github.io/agent-wrapper/`

## Website and GitHub Pages

The site lives in `docs/` and is deployed by
[`.github/workflows/pages.yml`](../.github/workflows/pages.yml). It is a static,
dependency-free landing page with a bilingual language switch, a case gallery
and the prompt-craft guides.

One-time setup:

1. Open **Settings → Pages**.
2. Set **Source** to **GitHub Actions**.
3. Run the **Deploy site** workflow, or push a change under `docs/`.
4. Confirm `https://jdchoo1.github.io/agent-wrapper/` loads and the language
   toggle works.
5. Set the About **Homepage** to the same URL.

The workflow deploys on `main` when `docs/` changes. The `github-pages`
environment only permits the `main` branch, so `dev` pushes do not deploy.
`docs/.nojekyll`, `robots.txt` and `sitemap.xml` are included. The site is
intentionally static; there is no build step and no third-party JavaScript.

## Social preview

Use `docs/assets/social-preview.png` (1280 × 640) in:

**Settings → General → Social preview → Edit**

Alt text should describe the image in plain language, for example:
"agent-wrapper desktop app showing structured prompt candidates and a terminal
agent wrapper diagram."

## Repository features

- Enable **Issues** with the templates in `.github/ISSUE_TEMPLATE/`, including
  the starter-task proposal.
- Enable **Discussions** for usage questions and show-and-tell. Link
  `SUPPORT.md` to it if enabled.
- Enable **Private vulnerability reporting** and reference `SECURITY.md`.
- Add branch protection for `main` and `dev`: require CI, require a pull request
  for `main`, and disallow force pushes to `main`.
- Pin the latest release and one "good first issue" after the first public
  release.
- Create the starter tasks from [CONTRIBUTING.md](../CONTRIBUTING.md#starter-tasks)
  and label them `good first issue` / `help wanted`. Keep the list small enough
  that every issue is real and current.

## Release discoverability

- Use semantic version tags such as `v0.1.0`.
- Give every release a short title and a summary of user-visible changes.
- Attach installers, per-platform `aw-<target>` binaries, and the matching
  `SHA256SUMS-<target>` file.
- Mention supported agents and platforms in the release notes.

## Apply metadata with GitHub CLI

If `gh` is installed and authenticated:

```bash
scripts/setup-github.sh
```

Review the script before running it. It only updates the repository description
and topics; the social preview and Discussions are UI settings.

## README SEO checklist

- Keep the first paragraph specific: what it is, who it is for, and what it does.
- Use descriptive headings and descriptive image alt text.
- Name supported agents and providers explicitly.
- Link to detailed docs instead of duplicating every table.
- Keep commands copy-pasteable and up to date.
- Prefer stable badges and release links over vanity metrics.
