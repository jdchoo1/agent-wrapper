# Third-party notices

The entire agent-wrapper project — original code, templates and documentation —
is licensed under the Apache License 2.0; see `LICENSE` and `NOTICE`. It also
contains a small amount of adapted prompt material. This file records the
attribution that must remain with the project.

## LangGPT structured prompt templates

The structured prompt layouts in:

- `core/templates/langgpt_dev.md`
- `core/templates/langgpt_image.md`

are adapted from [LangGPT](https://github.com/langgptai/LangGPT), created by
Yunzhong Jiangshu (云中江树), and are distributed under the Apache License 2.0.
A copy of that license is available at
`core/templates/LICENSE-APACHE-2.0`; additional attribution is in
`core/templates/NOTICE.md`.

The adaptation keeps the Role / Profile / Goal / Skills / Rules / Workflow /
Output style structure while changing the content and instructions for
agent-wrapper's candidate workflow.

## Meta-prompt and parser

The meta-prompt and candidate parsing logic in `core/src` are independently
written for this project and are not copied from a third-party prompt
optimizer.

## Dependencies

Rust dependencies are pinned in `Cargo.lock`; frontend dependencies are pinned in
`app/pnpm-lock.yaml`. Their own licenses apply. Run the relevant package
manager metadata commands if you need a complete dependency license inventory
for redistribution.

## Trademarks

Claude, Claude Code, OpenAI, Ollama, OpenCode, pi, Hermes and other names are
trademarks of their respective owners. agent-wrapper is not affiliated with or
endorsed by those projects.
