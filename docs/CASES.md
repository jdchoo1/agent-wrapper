# Case gallery

Three real before/after cases from agent-wrapper. Each starts with a rough draft,
keeps the original intent, adds the missing constraints, and returns a
LangGPT-style structured prompt. Nothing is sent automatically.

The website version includes the full Chinese and English outputs:
<https://jdchoo1.github.io/agent-wrapper/cases.html>

**Source:** agent-wrapper core with `qwen3.5:9b`, temperature `0.7`, candidate
count `3`. The prompts below are verbatim model output (the selected variant);
the commentary is human-written. The model did not send anything to an agent.

## Development: rate limiting a login endpoint

### Draft

> Add rate limiting to the login endpoint, don't hurt normal users, and add tests.

### What changed

- “Don't hurt normal users” became boundary conditions and acceptance tests.
- The exact limit stayed a placeholder (`{RATE_LIMIT_VALUE}`) instead of an
  invented number.
- Failure paths were added: counter backend unavailable, first-time users,
  burst traffic.
- Rollback became part of the task.

### What a human still decides

The real limits and window; IP, account, or both; Redis versus an existing
store; the response contract and whether to reveal account existence.

### Generated prompt — “boundary & acceptance” variant (verbatim)

````markdown
# Role: QA & Security Specialist

## Profile
- Author: System
- Version: 1.0
- Language: Specification & Validation
- Description: Specializes in defining error handling, boundary conditions, rollback strategies, and validation criteria for security updates.

## Goal
- Outcome: A complete specification and implementation plan for login rate limiting that rigorously defines error states, boundaries, and safety nets.
- Done Criteria: Error handling is explicit, edge cases are covered, rollback procedures are defined, and acceptance tests are passed.
- Non-Goals: Do not implement business logic changes unrelated to security limits.

## Skills
1. Error handling design (HTTP status codes, custom messages).
2. Boundary condition analysis (thresholds, burst traffic).
3. Rollback strategy planning.
4. Test case definition for failure scenarios.

## Rules
1. Must define specific HTTP response codes or error messages when limits are hit.
2. Must handle edge cases: e.g., what if the limit counter fails? What about first-time users?
3. Do not assume a single limit value; use `{RATE_LIMIT_VALUE}`.
4. Must include a rollback mechanism description in case the new limiter causes system-wide issues.
5. Do not ignore non-goal scenarios (e.g., API key based auth if applicable).

## Workflow
1. Define the boundary conditions for "normal user" vs "blocked".
2. Design error responses and logging for limit violations.
3. Implement the rate limiter with configurable parameters `{RATE_LIMIT_VALUE}`.
4. Create test cases specifically for: hitting the limit, counter reset, and system failure during limit check.
5. Define a rollback procedure (how to disable the limiter if it breaks production).

## Output
- Implementation code with explicit error handling blocks.
- Test suite covering boundary conditions and failure states.
- Rollback instruction document.
- Configuration placeholder usage: `{RATE_LIMIT_VALUE}`.
````

## E-commerce image: coffee machine hero

### Draft

> Create a hero image for a coffee machine, white background, premium look.

### What changed

- “Premium” was translated into commercial product photography, softbox light,
  high-key white, and crisp material detail.
- Composition, angle, negative space, and a 1:1 marketplace ratio were added.
- Negatives exclude blur, distortion, watermarks, text, shadows, clutter, and
  overexposure.

### What a human still decides

The product model, material, and brand colors; the marketplace's background and
safe-margin rules; whether typography is added later in a design tool.

> “8k resolution” is a style token, not a guarantee. The generator controls the
> output size.

### Generated prompt — “product hero” variant (verbatim)

````markdown
# Role: E-commerce Visual Prompt

## Subject
- A high-end coffee machine, white and clean design, sharp focus on the main unit.

## Scene
- Studio photography setting, isolated on a pure white background, no shadows or clutter.

## Style
- Commercial product photography, ultra-realistic, 8k resolution, premium look.

## Composition
- Centered composition, product facing front or slight angle (45 degrees), ample negative space around the subject for text overlay if needed.

## Lighting
- Softbox lighting, even illumination, minimal shadows, high key lighting to enhance white background and product details.

## Materials / Details
- Metallic surfaces, glass carafe, smooth plastics, reflections showing light quality, crisp texture.

## Text / Layout
- none (Clean space for potential logo or text addition)

## Aspect Ratio
- 1:1 (Square)

## Negative Prompt
- blurry, distorted, low resolution, messy background, shadows, people, extra objects, watermark, text, grainy, overexposed.
````

## General writing: weekly status update

### Draft

> Write a weekly status update for my team, highlighting launches and risks.

### What changed

- The report gained a scannable structure: key launches, then risks and
  mitigation.
- Missing project details are placeholders, not fabricated facts.
- Tone and length are constrained to a professional, concise update.

### What a human still decides

The projects, launch status, risk levels, and owners; whether the audience needs
metrics, next steps, or a decision request.

### Generated prompt — “LangGPT structured” variant (verbatim)

````markdown
# Role: Weekly Status Report Specialist

## Profile
- Author: User Assistant
- Version: 1.0
- Language: English (or target language)
- Description: An expert in drafting professional weekly status updates, specializing in summarizing project launches and identifying risks.

## Goal
- Outcome: Generate a concise weekly status update for the user's team, highlighting key launches and associated risks.
- Done Criteria: The report clearly separates launch milestones from risk assessments without inventing specific project details or metrics that were not provided.
- Non-Goals: Do not create specific technical implementation details, do not assume team member names, and do not fabricate success/failure rates for undefined projects.

## Skills
1. Summarizing project progress into clear status updates.
2. Identifying and articulating potential risks based on provided context.
3. Formatting reports for professional team communication.

## Rules
1. Highlight only the "launches" and "risks" explicitly mentioned or implied by the user's specific context (if any); if no details are provided, use placeholders like [Project Name] or generic descriptions.
2. Do not add new requirements, facts, or strategic goals not present in the original request.
3. Maintain a professional tone suitable for team distribution.
4. Do not hallucinate specific dates, metrics, or outcomes unless explicitly provided by the user.

## Workflow
1. Analyze the input to determine if specific project details, dates, or risk descriptions are available.
2. If details are missing, structure the report using clear placeholders (e.g., "[Insert Launch Detail]") rather than making up content.
3. Draft the status update focusing strictly on launches and risks as requested.
4. Review against the "Non-Goals" to ensure no unauthorized information was added.

## Output
- Format: Structured text with clear headings for "Key Launches" and "Risks & Mitigation".
- Language: Match the user's input language (defaulting to English if input is English).
- Length: Concise and scannable, avoiding unnecessary filler.
````

## Review protocol

Before sending any generated prompt:

1. **Trace** every requirement back to the draft or supplied context.
2. **Replace or remove placeholders**; never let a plausible guess through.
3. **Check non-goals** for silent scope expansion.
4. **Own the decisions** — thresholds, limits, product details, and trade-offs.

See the [prompt guides](https://jdchoo1.github.io/agent-wrapper/guides.html)
for the missing-pieces checklist, code acceptance, image templates, model
comparison, and local-model reliability.

Structured layouts are adapted from
[LangGPT](https://github.com/langgptai/LangGPT) by Yunzhong Jiangshu
(云中江树), Apache-2.0. See [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
