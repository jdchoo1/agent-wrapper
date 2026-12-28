// Enhancement orchestration ported from agent-wrapper core/src/enhance.rs.

import { buildSystemPrompt, buildUserPrompt, normalizeMode } from './prompts.js';
import { chatMessages } from './model.js';
import { parseCandidates } from './parse.js';

export async function enhanceWithContext({ model, mode, draft, context, candidateCount, temperature, signal, fetchImpl }) {
  if (typeof draft !== 'string' || !draft.trim()) {
    throw new Error('draft must not be empty');
  }
  const normalizedMode = normalizeMode(mode);
  const count = Math.max(1, Math.min(9, Number(candidateCount) || 3));
  const system = buildSystemPrompt(normalizedMode, count);
  const user = buildUserPrompt(draft, context);
  const maxTokens = Math.min(8000, 600 + count * 1200);
  const response = await chatMessages(
    model,
    [
      { role: 'system', content: system },
      { role: 'user', content: user },
    ],
    {
      model: model.model,
      temperature: Number.isFinite(temperature) ? temperature : 0.7,
      maxTokens,
    },
    signal,
    fetchImpl,
  );
  const candidates = parseCandidates(response, count);
  if (candidates.length === 0) {
    throw new Error('the model did not return any candidates');
  }
  return { candidates: candidates.slice(0, count), mode: normalizedMode, count, maxTokens };
}
