import test from 'node:test';
import assert from 'node:assert/strict';
import { Readable } from 'node:stream';

import { registerRoutes } from '../lib/http.js';
import { registerTool } from '../lib/tool.js';

const config = {
  provider: 'ollama',
  endpoint: 'http://localhost:11434',
  model: 'qwen3.5:9b',
  apiKey: '',
  timeoutSecs: 120,
  temperature: 0.7,
  candidateCount: 2,
  mode: 'dev',
  includeAgentContext: false,
  autoIdle: false,
};

function makeReq(method, url, body) {
  const chunks = body === undefined ? [] : [Buffer.from(JSON.stringify(body))];
  const req = Readable.from(chunks);
  req.method = method;
  req.url = url;
  req.headers = body === undefined ? {} : { 'content-type': 'application/json' };
  return req;
}

function makeRes() {
  return {
    statusCode: 200,
    headers: {},
    body: '',
    writableEnded: false,
    destroyed: false,
    setHeader(name, value) { this.headers[name] = value; },
    end(chunk) {
      if (chunk !== undefined) this.body += String(chunk);
      this.writableEnded = true;
    },
    on() { return this; },
  };
}

const owner = { principal: { kind: 'owner' } };

function setupRoute() {
  let route;
  const edits = [];
  const ctx = {
    fiber: { entry: { options: { id: 'dsh-agent-wrapper' } } },
    effect(fn) { return fn(); },
    webServer: {
      register(next) {
        route = next;
        return () => {};
      },
    },
    get(name) {
      if (name === 'configEditor') {
        return {
          async edit(_entry, change) {
            const next = change({ ...config });
            edits.push(next);
            Object.assign(config, next);
          },
        };
      }
      if (name === 'agents') return { get: () => undefined };
      return undefined;
    },
  };
  registerRoutes(ctx, { config, entry: ctx.fiber.entry });
  return { route, edits };
}

function withFetch(handler, run) {
  const realFetch = globalThis.fetch;
  globalThis.fetch = handler;
  return Promise.resolve()
    .then(run)
    .finally(() => { globalThis.fetch = realFetch; });
}

test('routes require an owner peer', async () => {
  const { route } = setupRoute();
  const res = makeRes();
  await route.handler(makeReq('GET', '/dsh-agent-wrapper/config'), res, { principal: { kind: 'user' } });
  assert.equal(res.statusCode, 403);
  assert.match(res.body, /owner access required/);
});

test('GET config returns the public configuration', async () => {
  const { route } = setupRoute();
  const res = makeRes();
  await route.handler(makeReq('GET', '/dsh-agent-wrapper/config'), res, owner);
  assert.equal(res.statusCode, 200);
  const payload = JSON.parse(res.body);
  assert.equal(payload.config.model, 'qwen3.5:9b');
  assert.equal(payload.config.hasApiKey, false);
  assert.equal('apiKey' in payload.config, false);
});

test('POST config validates and persists only submitted fields', async () => {
  const { route, edits } = setupRoute();
  const res = makeRes();
  await route.handler(makeReq('POST', '/dsh-agent-wrapper/config', {
    model: 'other-model',
    candidateCount: 4,
  }), res, owner);
  assert.equal(res.statusCode, 200);
  assert.equal(JSON.parse(res.body).config.model, 'other-model');
  assert.equal(JSON.parse(res.body).config.candidateCount, 4);
  assert.equal(edits.length, 1);
  assert.equal(edits[0].model, 'other-model');
  assert.equal(edits[0].candidateCount, 4);
  assert.equal(edits[0].provider, 'ollama');

  const invalid = makeRes();
  await route.handler(makeReq('POST', '/dsh-agent-wrapper/config', { candidateCount: 99 }), invalid, owner);
  assert.equal(invalid.statusCode, 400);
  assert.match(invalid.body, /between 1 and 9/);
});

test('POST models lists provider models through the endpoint', async () => {
  const { route } = setupRoute();
  let seenUrl;
  await withFetch(async (url, init) => {
    seenUrl = url;
    assert.equal(init.method, 'GET');
    return {
      ok: true,
      status: 200,
      text: async () => JSON.stringify({ models: [{ name: 'qwen3.5:9b' }, { model: 'qwen3-embedding' }] }),
    };
  }, async () => {
    const res = makeRes();
    await route.handler(makeReq('POST', '/dsh-agent-wrapper/models', {
      provider: 'ollama', endpoint: 'http://localhost:11434',
    }), res, owner);
    assert.equal(res.statusCode, 200);
    assert.deepEqual(JSON.parse(res.body).models, ['qwen3-embedding', 'qwen3.5:9b']);
  });
  assert.equal(seenUrl, 'http://localhost:11434/api/tags');
});

test('POST enhance returns candidates and the exact context', async () => {
  const { route } = setupRoute();
  let requestBody;
  let requestUrl;
  await withFetch(async (url, init) => {
    requestUrl = url;
    requestBody = JSON.parse(init.body);
    return {
      ok: true,
      status: 200,
      text: async () => JSON.stringify({
        message: { content: '@@CANDIDATE@@ 候选一\n提示词 A\n@@CANDIDATE@@ 候选二\n提示词 B\n@@END@@' },
      }),
    };
  }, async () => {
    const res = makeRes();
    await route.handler(makeReq('POST', '/dsh-agent-wrapper/enhance', {
      draft: '给登录加限流',
      includeContext: false,
      candidateCount: 2,
      sessionId: 'session-x',
    }), res, owner);
    assert.equal(res.statusCode, 200);
    const payload = JSON.parse(res.body);
    assert.equal(payload.candidates.length, 2);
    assert.equal(payload.candidates[0].label, '候选一');
    assert.equal(payload.candidates[1].content, '提示词 B');
    assert.equal(payload.context, '');
    assert.equal(payload.provider, 'ollama');
    assert.equal(payload.candidateCount, 2);
    assert.equal(typeof payload.elapsedMs, 'number');
  });
  assert.equal(requestUrl, 'http://localhost:11434/api/chat');
  assert.equal(requestBody.options.num_predict, 3000);
  assert.equal(requestBody.messages[0].role, 'system');
  assert.match(requestBody.messages[1].content, /给登录加限流/);
});

test('POST enhance validates input and reports unknown routes', async () => {
  const { route } = setupRoute();
  const empty = makeRes();
  await route.handler(makeReq('POST', '/dsh-agent-wrapper/enhance', { draft: '  ' }), empty, owner);
  assert.equal(empty.statusCode, 400);
  assert.match(empty.body, /draft must not be empty/);

  const missing = makeRes();
  await route.handler(makeReq('GET', '/dsh-agent-wrapper/nope'), missing, owner);
  assert.equal(missing.statusCode, 404);

  const wrongMethod = makeRes();
  await route.handler(makeReq('GET', '/dsh-agent-wrapper/enhance'), wrongMethod, owner);
  assert.equal(wrongMethod.statusCode, 405);
});

test('enhance_prompt tool returns candidate text and records no context', async () => {
  let tool;
  const ctx = {
    effect(fn) { return fn(); },
    tools: { register(definition) { tool = definition; return () => {}; } },
    get() { return undefined; },
  };
  const toolConfig = { ...config, includeAgentContext: false };
  registerTool(ctx, { config: toolConfig });
  assert.ok(tool);
  assert.equal(tool.name, 'enhance_prompt');
  assert.deepEqual(tool.parameters.required, ['draft']);

  await withFetch(async (url, init) => {
    assert.equal(url, 'http://localhost:11434/api/chat');
    assert.equal(JSON.parse(init.body).options.num_predict, 1800);
    return {
      ok: true,
      status: 200,
      text: async () => JSON.stringify({ message: { content: '@@CANDIDATE@@ 精简版\n提示词正文\n@@END@@' } }),
    };
  }, async () => {
    const output = await tool.execute({ draft: '写登录', count: 1, include_context: false }, {
      signal: AbortSignal.timeout(5000),
    });
    assert.match(output, /Generated 1 candidate/);
    assert.match(output, /## 1\. 精简版/);
    assert.match(output, /提示词正文/);
    assert.match(output, /Context sent: none\./);
  });

  await assert.rejects(() => tool.execute({ draft: '' }, {}), /draft must not be empty/);
  await assert.rejects(() => tool.execute({ draft: 'x', count: 0 }, {}), /count must be an integer/);
  await assert.rejects(() => tool.execute({ draft: 'x', mode: 'nope' }, {}), /mode must be/);
});
