import test from 'node:test';
import assert from 'node:assert/strict';

import { parseCandidates } from '../lib/parse.js';
import { buildSystemPrompt, buildUserPrompt, normalizeMode } from '../lib/prompts.js';
import {
  chatUrl, modelsUrl, extractChatContent, buildChatRequest, chatMessages, listModels,
} from '../lib/model.js';
import { applyConfigPatch, publicConfig, readConfig, DEFAULTS } from '../lib/config.js';
import { enhanceWithContext } from '../lib/enhance.js';

const OLLAMA = { provider: 'ollama', endpoint: 'http://localhost:11434', model: 'qwen3.5:9b', apiKey: '' };

test('parses marker format', () => {
  const content = [
    '@@CANDIDATE@@ 严谨开发版',
    '# Role: 后端工程师',
    '',
    '## Goal',
    '实现登录接口。',
    '',
    '@@CANDIDATE@@ 简报版：',
    '先实现最小可用的登录接口。',
    '@@END@@',
  ].join('\n');
  const candidates = parseCandidates(content, 3);
  assert.equal(candidates.length, 2);
  assert.equal(candidates[0].label, '严谨开发版');
  assert.match(candidates[0].content, /## Goal/);
  assert.equal(candidates[1].content, '先实现最小可用的登录接口。');
});

test('parses fenced JSON and JSON candidates', () => {
  const body = JSON.stringify({
    candidates: [
      { label: 'A', content: 'first' },
      { name: 'B', prompt: 'second' },
      'third',
    ],
  });
  const candidates = parseCandidates('```json\n' + body + '\n```', 5);
  assert.deepEqual(candidates.map(c => c.label), ['A', 'B', '方案 3']);
  assert.deepEqual(candidates.map(c => c.content), ['first', 'second', 'third']);
});

test('recovers repeated label/content pairs in one malformed object', () => {
  const content = '{"label":"one","content":"first"}{"label":"two","content":"second"}';
  const candidates = parseCandidates(content, 5);
  assert.deepEqual(candidates, [
    { label: 'one', content: 'first' },
    { label: 'two', content: 'second' },
  ]);
});

test('falls back to numbered text', () => {
  const content = '1. 第一个：\n内容A\n2. 第二个:\n内容B';
  const candidates = parseCandidates(content, 5);
  assert.deepEqual(candidates, [
    { label: '第一个', content: '内容A' },
    { label: '第二个', content: '内容B' },
  ]);
});

test('rejects unsupported response shapes', () => {
  assert.throws(() => parseCandidates('just some plain prose', 3), /supported format/);
});

test('system prompts carry LangGPT structure and marker contract', () => {
  const dev = buildSystemPrompt('dev', 3);
  assert.match(dev, /## Profile/);
  assert.match(dev, /## Workflow/);
  assert.match(dev, /候选 3/);
  assert.match(dev, /@@CANDIDATE@@/);
  assert.match(dev, /@@END@@/);
  const image = buildSystemPrompt('image', 2);
  assert.match(image, /## Composition/);
  assert.match(image, /## Negative Prompt/);
  assert.match(image, /候选 2/);
  assert.equal(normalizeMode(' UNKNOWN '), 'dev');
  assert.equal(normalizeMode('image'), 'image');
});

test('user prompt includes optional context', () => {
  const prompt = buildUserPrompt('帮我加登录', 'Rust + React');
  assert.match(prompt, /帮我加登录/);
  assert.match(prompt, /Rust \+ React/);
  assert.doesNotMatch(buildUserPrompt('draft', '   '), /可选上下文/);
});

test('normalizes provider URLs', () => {
  assert.equal(chatUrl('ollama', 'http://localhost:11434'), 'http://localhost:11434/api/chat');
  assert.equal(modelsUrl('ollama', 'http://localhost:11434'), 'http://localhost:11434/api/tags');
  assert.equal(chatUrl('ollama', 'http://localhost:11434/v1/'), 'http://localhost:11434/v1/chat/completions');
  assert.equal(chatUrl('openai', 'https://api.deepseek.com'), 'https://api.deepseek.com/v1/chat/completions');
  assert.equal(modelsUrl('openai', 'https://api.deepseek.com'), 'https://api.deepseek.com/v1/models');
  assert.equal(
    chatUrl('openai', 'https://api.openai.com/v1/chat/completions'),
    'https://api.openai.com/v1/chat/completions',
  );
});

test('builds native Ollama and OpenAI payloads', () => {
  const native = buildChatRequest(OLLAMA, [{ role: 'user', content: 'hello' }], {
    model: OLLAMA.model, temperature: 0.2, maxTokens: 100,
  });
  assert.equal(native.payload.options.num_predict, 100);
  assert.equal(native.payload.options.temperature, 0.2);
  assert.equal(native.payload.think, false);
  const openai = buildChatRequest({ ...OLLAMA, provider: 'openai', endpoint: 'https://api.example.com', apiKey: 'sk-test' }, [
    { role: 'user', content: 'hi' },
  ], { model: 'other-model', temperature: 0.5, maxTokens: 50 });
  assert.equal(openai.url, 'https://api.example.com/v1/chat/completions');
  assert.equal(openai.apiKey, 'sk-test');
  assert.equal(openai.payload.model, 'other-model');
  assert.equal(openai.payload.max_tokens, 50);
});

test('extracts content with thinking fallback', () => {
  assert.equal(extractChatContent({ message: { content: 'hello' } }), 'hello');
  assert.equal(extractChatContent({ choices: [{ message: { content: 'hello' } }] }), 'hello');
  assert.equal(extractChatContent({ message: { content: '', thinking: 'reasoning text' } }), 'reasoning text');
  assert.equal(extractChatContent({ choices: [{ message: { content: '', reasoning_content: 'r' } }] }), 'r');
  assert.equal(extractChatContent({}), undefined);
});

test('enhances through an injected model transport', async () => {
  let seenRequest;
  const fetchImpl = async (url, init) => {
    seenRequest = { url, body: JSON.parse(init.body) };
    return {
      ok: true,
      status: 200,
      text: async () => JSON.stringify({
        message: { content: '@@CANDIDATE@@ 方案一\n完整提示词 A\n@@CANDIDATE@@ 方案二\n完整提示词 B\n@@END@@' },
      }),
    };
  };
  const result = await enhanceWithContext({
    model: OLLAMA, mode: 'dev', draft: '加登录', context: 'Rust + React',
    candidateCount: 2, temperature: 0.7, fetchImpl,
  });
  assert.equal(result.candidates.length, 2);
  assert.equal(result.candidates[0].label, '方案一');
  assert.equal(result.candidates[1].content, '完整提示词 B');
  assert.equal(seenRequest.url, 'http://localhost:11434/api/chat');
  assert.equal(seenRequest.body.messages[0].role, 'system');
  assert.match(seenRequest.body.messages[1].content, /Rust \+ React/);
  assert.equal(seenRequest.body.options.num_predict, 3000);
  assert.equal(seenRequest.body.stream, false);
});

test('lists models from native and OpenAI payloads', async () => {
  const nativeFetch = async () => ({
    ok: true, status: 200,
    text: async () => JSON.stringify({ models: [{ name: 'b' }, { model: 'a' }, { name: 'b' }] }),
  });
  assert.deepEqual(await listModels(OLLAMA, undefined, nativeFetch), ['a', 'b']);
  const openaiFetch = async () => ({
    ok: true, status: 200,
    text: async () => JSON.stringify({ data: [{ id: 'gpt-x' }] }),
  });
  assert.deepEqual(await listModels({ ...OLLAMA, provider: 'openai', endpoint: 'https://api.example.com' }, undefined, openaiFetch), ['gpt-x']);
});

test('surfaces HTTP errors with status and bounded body', async () => {
  const fetchImpl = async () => ({
    ok: false,
    status: 404,
    text: async () => 'missing model\n',
  });
  await assert.rejects(
    chatMessages(OLLAMA, [{ role: 'user', content: 'x' }], { temperature: 0.7 }, undefined, fetchImpl),
    /HTTP 404: missing model/,
  );
});

test('config validation and public projection', () => {
  const current = { ...DEFAULTS };
  const ok = applyConfigPatch(current, {
    provider: 'openai', endpoint: 'https://api.example.com/', model: 'gpt-x',
    apiKey: 'secret', timeoutSecs: 30, temperature: 0.2, candidateCount: 5,
    mode: 'image', includeAgentContext: false, autoIdle: true,
  });
  assert.equal(ok.next.endpoint, 'https://api.example.com');
  assert.equal(ok.next.provider, 'openai');
  assert.equal(ok.changed.length, 10);
  assert.equal(publicConfig(ok.next).hasApiKey, true);
  assert.equal('apiKey' in publicConfig(ok.next), false);
  assert.throws(() => applyConfigPatch(current, { endpoint: 'ftp://x' }), /http/);
  assert.throws(() => applyConfigPatch(current, { candidateCount: 0 }), /between 1 and 9/);
  assert.throws(() => applyConfigPatch(current, { mode: 'weird' }), /dev, image, or general/);
  assert.throws(() => applyConfigPatch(current, { temperature: 9 }), /temperature/);
  assert.throws(() => applyConfigPatch(current, {}), /no supported/);
});

test('reads volatile config references', () => {
  const refs = {
    provider: { get: () => 'openai' },
    endpoint: { get: () => 'https://api.example.com/v1' },
    model: { get: () => 'gpt-x' },
    apiKey: { get: () => 'secret' },
    timeoutSecs: { get: () => 45 },
    temperature: { get: () => 0.3 },
    candidateCount: { get: () => 4 },
    mode: { get: () => 'general' },
    includeAgentContext: { get: () => false },
    autoIdle: { get: () => true },
  };
  const config = readConfig(refs);
  assert.equal(config.provider, 'openai');
  assert.equal(config.timeoutSecs, 45);
  assert.equal(config.candidateCount, 4);
  assert.equal(config.mode, 'general');
  assert.equal(config.includeAgentContext, false);
  assert.equal(config.autoIdle, true);
  assert.equal(config.apiKey, 'secret');
});
