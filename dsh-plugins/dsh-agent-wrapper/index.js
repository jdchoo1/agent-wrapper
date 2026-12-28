// Host half of the agent-wrapper DSH bundle.
//
// Ports agent-wrapper's prompt enhancement to DeepSeek Harness:
// - converts a rough draft into 1–9 structured prompt candidates through
//   Ollama or any OpenAI-compatible endpoint;
// - associates optional session context (recent conversation + git state);
// - exposes the enhancement as a model tool and as owner-only HTTP routes
//   consumed by the Client composer UI.

import { registerRoutes } from './lib/http.js';
import { registerTool } from './lib/tool.js';

export const name = 'dsh-agent-wrapper';

export function apply(ctx, config) {
  const entry = ctx.fiber?.entry;
  ctx.inject(['webServer'], (scope) => {
    registerRoutes(scope, { config, entry });
  });
  ctx.inject(['tools'], (scope) => {
    registerTool(scope, { config });
  });
}
