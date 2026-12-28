// Owner-only HTTP routes consumed by the Client UI over same-origin fetch.

import { readConfig, applyConfigPatch, publicConfig } from './config.js';
import { listModels, normalizeProvider } from './model.js';
import { enhanceWithContext } from './enhance.js';
import { collectSessionContext } from './context.js';

export const ROUTE_PREFIX = '/dsh-agent-wrapper';
export const ROUTES = Object.freeze({
  config: `${ROUTE_PREFIX}/config`,
  models: `${ROUTE_PREFIX}/models`,
  enhance: `${ROUTE_PREFIX}/enhance`,
});

const MAX_BODY_BYTES = 1024 * 1024;
const MODES = ['dev', 'image', 'general'];

class HttpError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

function sendJson(res, status, payload) {
  if (res.writableEnded || res.destroyed) return;
  res.statusCode = status;
  res.setHeader('content-type', 'application/json; charset=utf-8');
  res.setHeader('cache-control', 'no-store');
  res.end(JSON.stringify(payload));
}

async function readJsonBody(req) {
  const chunks = [];
  let size = 0;
  for await (const chunk of req) {
    size += chunk.length;
    if (size > MAX_BODY_BYTES) {
      req.resume();
      throw new HttpError(413, 'request body too large');
    }
    chunks.push(chunk);
  }
  if (chunks.length === 0) return {};
  let parsed;
  try {
    parsed = JSON.parse(Buffer.concat(chunks).toString('utf8'));
  } catch {
    throw new HttpError(400, 'request body must be valid JSON');
  }
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new HttpError(400, 'request body must be a JSON object');
  }
  return parsed;
}

function requestAbort(res) {
  const controller = new AbortController();
  res.on('close', () => {
    if (!res.writableEnded) controller.abort(new Error('client closed the request'));
  });
  return controller;
}

function timedSignal(signal, timeoutSecs) {
  const timeout = AbortSignal.timeout(Math.max(1, Math.round(timeoutSecs)) * 1000);
  return { timeout, signal: signal ? AbortSignal.any([signal, timeout]) : timeout };
}

function errorMessage(error) {
  return error instanceof Error ? error.message : String(error);
}

function validateMode(value) {
  const mode = String(value ?? '').trim().toLowerCase();
  if (!MODES.includes(mode)) throw new HttpError(400, 'mode must be dev, image, or general');
  return mode;
}

function validateCount(value) {
  const count = Number(value);
  if (!Number.isInteger(count) || count < 1 || count > 9) {
    throw new HttpError(400, 'candidateCount must be an integer between 1 and 9');
  }
  return count;
}

async function handleConfig(ctx, config, entry, req, res) {
  if (req.method === 'GET') {
    sendJson(res, 200, { config: publicConfig(readConfig(config)) });
    return;
  }
  if (req.method !== 'POST') throw new HttpError(405, 'method not allowed');
  const body = await readJsonBody(req);
  const current = readConfig(config);
  let result;
  try {
    result = applyConfigPatch(current, body);
  } catch (error) {
    throw new HttpError(400, errorMessage(error));
  }
  const editor = ctx.get('configEditor');
  if (!entry || !editor) {
    throw new HttpError(501, 'configuration cannot be saved in this profile');
  }
  const update = {};
  for (const key of result.changed) update[key] = result.next[key];
  try {
    await editor.edit(entry, row => ({ ...row, ...update }));
  } catch (error) {
    throw new HttpError(409, errorMessage(error));
  }
  sendJson(res, 200, { config: publicConfig(result.next) });
}

async function handleModels(ctx, config, req, res, abort) {
  if (req.method !== 'POST') throw new HttpError(405, 'method not allowed');
  const body = await readJsonBody(req);
  const current = readConfig(config);
  const provider = body.provider !== undefined ? normalizeProvider(body.provider) : current.provider;
  const endpoint = body.endpoint !== undefined
    ? String(body.endpoint ?? '').trim().replace(/\/+$/, '')
    : current.endpoint;
  if (!/^https?:\/\//i.test(endpoint)) {
    throw new HttpError(400, 'endpoint must start with http:// or https://');
  }
  const apiKey = typeof body.apiKey === 'string' && body.apiKey.trim()
    ? body.apiKey.trim()
    : current.apiKey;
  const model = {
    provider,
    endpoint,
    model: body.model !== undefined ? String(body.model) : current.model,
    apiKey,
  };
  const { timeout, signal } = timedSignal(abort.signal, 20);
  let models;
  try {
    models = await listModels(model, signal);
  } catch (error) {
    if (timeout.aborted) throw new HttpError(504, 'model discovery timed out');
    throw new HttpError(502, errorMessage(error));
  }
  sendJson(res, 200, { models });
}

async function handleEnhance(ctx, config, req, res, abort) {
  if (req.method !== 'POST') throw new HttpError(405, 'method not allowed');
  const body = await readJsonBody(req);
  const current = readConfig(config);
  const draft = typeof body.draft === 'string' ? body.draft : '';
  if (!draft.trim()) throw new HttpError(400, 'draft must not be empty');
  const mode = body.mode !== undefined ? validateMode(body.mode) : current.mode;
  const candidateCount = body.candidateCount !== undefined
    ? validateCount(body.candidateCount)
    : current.candidateCount;
  const includeContext = body.includeContext !== undefined
    ? Boolean(body.includeContext)
    : current.includeAgentContext;
  const extraContext = typeof body.context === 'string' ? body.context.trim() : '';
  const sessionId = typeof body.sessionId === 'string' ? body.sessionId : '';

  let context = '';
  if (includeContext) {
    try {
      context = await collectSessionContext(ctx, sessionId);
    } catch {
      context = '';
    }
    if (extraContext) context = context ? `${context}\n\n${extraContext}` : extraContext;
  } else if (extraContext) {
    context = extraContext;
  }

  const model = {
    provider: current.provider,
    endpoint: current.endpoint,
    model: current.model,
    apiKey: current.apiKey,
  };
  const { timeout, signal } = timedSignal(abort.signal, current.timeoutSecs);
  const startedAt = Date.now();
  let result;
  try {
    result = await enhanceWithContext({
      model,
      mode,
      draft,
      context,
      candidateCount,
      temperature: current.temperature,
      signal,
    });
  } catch (error) {
    if (abort.signal.aborted) return;
    if (timeout.aborted) {
      throw new HttpError(504, `model request timed out after ${current.timeoutSecs}s`);
    }
    throw new HttpError(502, errorMessage(error));
  }
  sendJson(res, 200, {
    candidates: result.candidates,
    context,
    elapsedMs: Date.now() - startedAt,
    provider: current.provider,
    model: current.model,
    mode: result.mode,
    candidateCount: result.count,
  });
}

/**
 * Register all owner-only plugin routes under one prefix.
 * @param ctx - Host context with the webServer service.
 * @param options - Plugin config refs and the Loader entry for config persistence.
 */
export function registerRoutes(ctx, options) {
  const { config, entry } = options;
  ctx.effect(() => ctx.webServer.register({
    kind: 'prefix',
    auth: 'required',
    path: ROUTE_PREFIX,
    handler: async (req, res, peer) => {
      const abort = requestAbort(res);
      try {
        if (peer?.principal?.kind !== 'owner') {
          sendJson(res, 403, { error: 'owner access required' });
          return;
        }
        const url = new URL(String(req.url), 'http://localhost');
        const pathname = url.pathname.replace(/\/+$/, '');
        if (pathname === ROUTES.config) {
          await handleConfig(ctx, config, entry, req, res);
        } else if (pathname === ROUTES.models) {
          await handleModels(ctx, config, req, res, abort);
        } else if (pathname === ROUTES.enhance) {
          await handleEnhance(ctx, config, req, res, abort);
        } else {
          throw new HttpError(404, 'route not found');
        }
      } catch (error) {
        if (abort.signal.aborted) return;
        const status = error instanceof HttpError ? error.status : 500;
        if (status === 405) res.setHeader('allow', 'GET, POST');
        sendJson(res, status, { error: errorMessage(error) });
      }
    },
  }), 'dsh-agent-wrapper: HTTP routes');
}
