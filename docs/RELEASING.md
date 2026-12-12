# Releasing and thanking contributors

This is the maintainer checklist for a release. It keeps the release notes
accurate and makes contributor recognition part of the process, not an
afterthought.

## Before the release

- [ ] Confirm the release scope in `CHANGELOG.md`.
- [ ] Run `scripts/smoke-test.sh`.
- [ ] Run the app's frontend checks: `cd app && pnpm build`.
- [ ] Check the website locally and deploy the latest `docs/`.
- [ ] Verify the `aw` install path and the version in `Cargo.toml`.
- [ ] Review open pull requests: merge what is ready, and comment on what is
      not. Do not let a small PR sit without a status.
- [ ] Confirm no secrets, local config, transcripts, or private prompts are in
      the diff.

## Release notes

GitHub's generated notes list merged pull requests and new contributors. Keep
that section and add a short human summary:

```markdown
## Highlights
- ...

## Thanks
Thanks to @contributor for ... and to everyone who reported an issue or tested
a terminal agent this cycle.

New contributors: @name, @name
```

- Link the issue or pull request for each user-visible change.
- Credit docs, translations, case studies, and compatibility reports, not only
  code.
- If a contribution was reverted or not merged, do not list it as shipped.

## Tag and publish

1. Merge `dev` into `main` after CI passes.
2. Create a signed or annotated tag following the existing versioning.
3. Let the release workflow build the app and `aw` artifacts.
4. Publish the release with the notes above.
5. Confirm the Pages deployment is current.

## After the release

- Add first-time contributors to `CONTRIBUTORS.md` if they did not add
  themselves.
- Thank the contributors in the pull request or issue where they contributed.
- Close the issues that shipped, and update the roadmap.
- Open follow-up issues for anything intentionally deferred.
- Post a short release note where users ask questions. Do not spam.

## Response targets

- Acknowledge a new issue or pull request within 3 business days.
- Give a first review or a clear next step within 7 business days for focused
  pull requests.
- If a change is out of scope, say so explicitly and suggest the nearest useful
  alternative.

These are targets, not a legal SLA. If you cannot meet them, leave a status
comment so contributors are not left guessing.
