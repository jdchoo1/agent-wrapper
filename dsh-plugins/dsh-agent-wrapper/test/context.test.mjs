import test from 'node:test';
import assert from 'node:assert/strict';

import { collectSessionContext } from '../lib/context.js';

test('collects recent user/assistant conversation for a session', async () => {
  const session = {
    header: { cwd: '/definitely/not/a/real/path/for/context-test' },
    deriveMessages() {
      return [
        { role: 'system', content: [{ type: 'text', text: 'system prompt omitted' }] },
        { role: 'user', content: [{ type: 'text', text: '帮我给登录接口加限流' }] },
        { role: 'assistant', content: [{ type: 'text', text: '可以，先确认阈值。' }, { type: 'reasoning', text: 'internal' }] },
        { role: 'tool', content: [{ type: 'text', text: 'tool output omitted' }] },
        { role: 'user', content: '再加测试' },
      ];
    },
  };
  const ctx = {
    get(name) {
      if (name === 'agents') return { get: id => (id === 'session-1' ? { id, session } : undefined) };
      if (name === 'workingDirectory') return { get: () => session.header.cwd };
      return undefined;
    },
  };
  const context = await collectSessionContext(ctx, 'session-1');
  assert.match(context, /\[Project\]/);
  assert.match(context, /cwd: \/definitely\/not\/a\/real\/path\/for\/context-test/);
  assert.match(context, /\[Recent conversation\]/);
  assert.match(context, /User: 帮我给登录接口加限流/);
  assert.match(context, /Assistant: 可以，先确认阈值。/);
  assert.match(context, /User: 再加测试/);
  assert.doesNotMatch(context, /system prompt omitted/);
  assert.doesNotMatch(context, /tool output omitted/);
  assert.doesNotMatch(context, /internal/);
});

test('returns an empty context when no session is available', async () => {
  const ctx = { get: () => undefined };
  assert.equal(await collectSessionContext(ctx, 'missing'), '');
  assert.equal(await collectSessionContext(ctx, ''), '');
});
