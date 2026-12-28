// Agent tool surface mirroring the Client action: enhance a draft into
// complete prompt candidates. One operation, two callers.

import { readConfig } from './config.js';
import { enhanceWithContext } from './enhance.js';
import { collectSessionContext } from './context.js';

const MODES = ['dev', 'image', 'general'];

/**
 * Register the enhance_prompt tool.
 * @param ctx - Host context with the tools service.
 * @param options - Plugin config refs.
 */
export function registerTool(ctx, options) {
  const { config } = options;
  const definition = {
    name: 'enhance_prompt',
    description: 'Rewrite a rough prompt draft into complete, ready-to-send prompt candidates. Use when the user wants a draft prompt improved, polished, or structured. Supports development, image-generation, and general modes. Returns candidate labels and their full prompt text; it never sends or applies a prompt.',
    parameters: {
      type: 'object',
      additionalProperties: false,
      required: ['draft'],
      properties: {
        draft: {
          type: 'string',
          description: 'The rough prompt draft to refine.',
        },
        mode: {
          type: 'string',
          description: 'Candidate focus: dev (default, software tasks), image (image generation), or general.',
        },
        count: {
          type: 'integer',
          description: 'Number of candidates, 1–9. Defaults to the configured candidate count.',
        },
        include_context: {
          type: 'boolean',
          description: 'Include this session’s recent conversation and local git state as context. Defaults to the configured setting.',
        },
        context: {
          type: 'string',
          description: 'Optional extra context to include verbatim in the enhancement request.',
        },
      },
    },
    output: {
      schema: { type: 'string' },
      render: (_args, value) => [{ type: 'text', text: typeof value === 'string' ? value : String(value) }],
    },
    async execute(rawArgs, exec) {
      const args = rawArgs && typeof rawArgs === 'object' ? rawArgs : {};
      if (typeof args.draft !== 'string' || !args.draft.trim()) {
        throw new Error('draft must not be empty');
      }
      const current = readConfig(config);
      const mode = args.mode === undefined ? current.mode : String(args.mode).trim().toLowerCase();
      if (!MODES.includes(mode)) throw new Error('mode must be dev, image, or general');
      const candidateCount = args.count === undefined ? current.candidateCount : Number(args.count);
      if (!Number.isInteger(candidateCount) || candidateCount < 1 || candidateCount > 9) {
        throw new Error('count must be an integer between 1 and 9');
      }
      const includeContext = args.include_context === undefined
        ? current.includeAgentContext
        : Boolean(args.include_context);
      const sessionId = exec.agent?.id;
      let context = '';
      if (includeContext) {
        try {
          context = await collectSessionContext(ctx, sessionId);
        } catch {
          context = '';
        }
      }
      const extra = typeof args.context === 'string' ? args.context.trim() : '';
      if (extra) context = context ? `${context}\n\n${extra}` : extra;

      const timeout = AbortSignal.timeout(Math.max(1, Math.round(current.timeoutSecs)) * 1000);
      const signal = exec.signal ? AbortSignal.any([exec.signal, timeout]) : timeout;
      const startedAt = Date.now();
      let result;
      try {
        result = await enhanceWithContext({
          model: {
            provider: current.provider,
            endpoint: current.endpoint,
            model: current.model,
            apiKey: current.apiKey,
          },
          mode,
          draft: args.draft,
          context,
          candidateCount,
          temperature: current.temperature,
          signal,
        });
      } catch (error) {
        if (timeout.aborted) throw new Error(`model request timed out after ${current.timeoutSecs}s`);
        throw error;
      }
      const elapsedMs = Date.now() - startedAt;
      const lines = [
        `Generated ${result.candidates.length} candidate(s) with ${current.provider}/${current.model} in ${elapsedMs} ms. Choose one and present its full text to the user.`,
      ];
      result.candidates.forEach((candidate, index) => {
        lines.push(`\n## ${index + 1}. ${candidate.label}\n\n${candidate.content}`);
      });
      lines.push(context
        ? `\nContext sent: ${context.length} characters (recent conversation and/or project git state).`
        : '\nContext sent: none.');
      return lines.join('\n');
    },
  };
  ctx.effect(() => ctx.tools.register(definition), 'dsh-agent-wrapper: enhance_prompt tool');
}
