# Content calendar

The website and docs are part of the product. This calendar keeps the writing
focused on real questions from people using terminal agents, rather than
generic AI news.

Live site: <https://jdchoo1.github.io/agent-wrapper/>

## Published

| # | Topic | Format | Where |
| --- | --- | --- | --- |
| 01 | What colloquial prompts leave out | Guide | [Prompt gaps](https://jdchoo1.github.io/agent-wrapper/guides.html#prompt-gaps) |
| 02 | A code-task acceptance checklist | Guide + copyable template | [Code acceptance](https://jdchoo1.github.io/agent-wrapper/guides.html#code-acceptance) |
| 03 | E-commerce image prompt template | Guide + template | [Image prompts](https://jdchoo1.github.io/agent-wrapper/guides.html#image-prompts) |
| 04 | 3B / 7B / 9B model comparison | Reproducible protocol | [Model comparison](https://jdchoo1.github.io/agent-wrapper/guides.html#model-comparison) |
| 05 | Keeping local models from inventing | Guide + verification checklist | [Local models](https://jdchoo1.github.io/agent-wrapper/guides.html#local-models) |
| 06 | From a vague request to delivery | Real case + GIF | [Real case](https://jdchoo1.github.io/agent-wrapper/guides.html#real-case) and [case gallery](https://jdchoo1.github.io/agent-wrapper/cases.html) |

The case gallery contains three worked examples in LangGPT structure:
development, e-commerce image, and general writing. The development example is
generated with the real `aw` flow and `qwen3.5:9b`, then reviewed and edited.

## Upcoming

| Topic | Format | Notes |
| --- | --- | --- |
| Ollama and LM Studio setup recipes | Guide | Include context length, model size, and a tested config. |
| OpenCode / pi / Hermes compatibility report | Case + test transcript | Use a real terminal recording; redact secrets. |
| A template gallery for industry prompts | Template collection | Legal, healthcare, finance, education. |
| Real 3B / 7B / 9B results | Benchmark report | Only publish after the protocol has been run; include raw outputs. |
| README and guide translations | Translation | Keep commands and structure identical. |
| Prompt anti-patterns | Short guide | One pattern, one before/after, one fix. |
| What changed in the latest release | Release note | Link the PRs and thank contributors. |

## Editorial rules

- Start from a real draft, issue, or compatibility report. Do not invent a
  problem to make a post.
- Show a before/after, not just an opinion.
- Disclose the model, version or digest, temperature, and whether the output was
  edited by a human.
- Never publish fabricated benchmark numbers. A protocol with no results is
  more useful than invented results.
- Include a reproducible command or a copyable template when possible.
- Keep UI claims tied to the current app. Add a screenshot or GIF for visual
  changes.
- Prefer one clear idea per piece. Link to the related guide instead of
  repeating everything.
- Bilingual pages keep the same structure; code blocks and commands stay
  identical.

## Proposing a topic

1. Open a [starter task proposal](https://github.com/jdchoo1/agent-wrapper/issues/new?template=task.yml)
   with the topic, audience, format, and a one-paragraph outline.
2. Say whether you can write it, or whether you are requesting it.
3. A maintainer will confirm scope and add labels.
4. Open a pull request against `dev`. For the website, update the page under
   `docs/`; for repo docs, update the Markdown source as well.

Content contributions follow the same review and recognition process as code.
See [CONTRIBUTING.md](../CONTRIBUTING.md).
