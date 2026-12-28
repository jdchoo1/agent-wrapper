// Model provider client ported from agent-wrapper core/src/model.rs.
// Supports Ollama's native /api/chat API and any OpenAI-compatible endpoint.

import { truncateChars } from './util.js';

export const DEFAULT_OLLAMA_ENDPOINT = 'http://localhost:11434';
export const DEFAULT_OPENAI_ENDPOINT = 'https://api.openai.com/v1';

export function normalizeProvider(value) {
  const key = String(value ?? '').trim().toLowerCase();
  if (key === 'openai' || key === 'openai-compatible' || key === 'openai_compatible') return 'openai';
  return 'ollama';
}

export function providerLabel(provider) {
  return normalizeProvider(provider) === 'openai' ? 'OpenAI Compatible' : 'Ollama';
}

function usesOpenAiApi(provider, endpoint) {
  if (normalizeProvider(provider) === 'openai') return true;
  const lower = String(endpoint ?? '').toLowerCase();
  return lower.endsWith('/v1') || lower.includes('/v1/');
}

function openaiBase(endpoint) {
  let base = String(endpoint ?? '');
  for (const suffix of ['/chat/completions', '/completions']) {
    if (base.endsWith(suffix)) {
      base = base.slice(0, -suffix.length);
      break;
    }
  }
  base = base.replace(/\/+$/, '');
  if (base.endsWith('/v1') || base.includes('/v1/')) return base;
  return `${base}/v1`;
}

function nativeBase(endpoint) {
  const base = String(endpoint ?? '').replace(/\/+$/, '');
  return base.endsWith('/api') ? base : `${base}/api`;
}

export function chatUrl(provider, endpoint) {
  const base = String(endpoint ?? '').replace(/\/+$/, '');
  return usesOpenAiApi(provider, base)
    ? `${openaiBase(base)}/chat/completions`
    : `${nativeBase(base)}/chat`;
}

export function modelsUrl(provider, endpoint) {
  const base = String(endpoint ?? '').replace(/\/+$/, '');
  return usesOpenAiApi(provider, base)
    ? `${openaiBase(base)}/models`
    : `${nativeBase(base)}/tags`;
}

export function buildChatRequest(model, messages, options = {}) {
  const provider = normalizeProvider(model.provider);
  const url = chatUrl(provider, model.endpoint);
  const modelName = options.model || model.model;
  const temperature = Number.isFinite(options.temperature) ? options.temperature : 0.7;
  const messagesJson = messages.map(message => ({ role: message.role, content: message.content }));
  let payload;
  if (usesOpenAiApi(provider, model.endpoint)) {
    payload = {
      model: modelName,
      messages: messagesJson,
      temperature,
      stream: false,
    };
    if (options.maxTokens !== undefined) payload.max_tokens = options.maxTokens;
  } else {
    const optionsBody = { temperature };
    if (options.maxTokens !== undefined) optionsBody.num_predict = options.maxTokens;
    payload = {
      model: modelName,
      messages: messagesJson,
      stream: false,
      // Prompt rewriting benefits more from latency than deliberation.
      // Ollama ignores this flag for non-thinking models.
      think: false,
      options: optionsBody,
    };
  }
  const apiKey = String(model.apiKey ?? '').trim();
  return { url, apiKey: apiKey || null, payload };
}

function headersFor(apiKey, includeContentType) {
  const headers = {};
  if (apiKey) headers.authorization = `Bearer ${apiKey}`;
  if (includeContentType) headers['content-type'] = 'application/json';
  return headers;
}

async function responseJson(url, response) {
  const text = await response.text();
  if (!response.ok) {
    const body = truncateChars(text.replace(/[\r\n]+/g, ' ').trim(), 400);
    throw new Error(`${url} returned HTTP ${response.status}: ${body}`);
  }
  try {
    return JSON.parse(text);
  } catch (error) {
    throw new Error(`could not decode response from ${url}: ${error.message}`);
  }
}

export async function chatMessages(model, messages, options, signal, fetchImpl = globalThis.fetch) {
  const request = buildChatRequest(model, messages, options);
  const response = await fetchImpl(request.url, {
    method: 'POST',
    headers: headersFor(request.apiKey, true),
    body: JSON.stringify(request.payload),
    signal,
  });
  const data = await responseJson(request.url, response);
  const content = extractChatContent(data);
  if (content === undefined) {
    throw new Error(`response from ${request.url} did not contain assistant content: ${truncateChars(JSON.stringify(data), 400)}`);
  }
  return content;
}

export async function listModels(model, signal, fetchImpl = globalThis.fetch) {
  const provider = normalizeProvider(model.provider);
  const url = modelsUrl(provider, model.endpoint);
  const apiKey = String(model.apiKey ?? '').trim();
  const response = await fetchImpl(url, {
    method: 'GET',
    headers: headersFor(apiKey || null, false),
    signal,
  });
  const data = await responseJson(url, response);
  const models = [];
  if (Array.isArray(data.models)) {
    for (const item of data.models) {
      if (typeof item?.name === 'string') models.push(item.name);
      else if (typeof item?.model === 'string') models.push(item.model);
    }
  }
  if (Array.isArray(data.data)) {
    for (const item of data.data) {
      if (typeof item?.id === 'string') models.push(item.id);
    }
  }
  return [...new Set(models)].sort();
}

export function extractChatContent(response) {
  const read = path => path.split('.').reduce((value, key) => (value == null ? undefined : value[key]), response);
  for (const path of ['message.content', 'choices.0.message.content']) {
    const content = read(path);
    if (typeof content === 'string' && content.trim()) return content;
  }
  for (const path of [
    'message.thinking',
    'choices.0.message.reasoning_content',
    'choices.0.message.reasoning',
    'choices.0.text',
    'response',
  ]) {
    const content = read(path);
    if (typeof content === 'string' && content.trim()) return content;
  }
  return undefined;
}
