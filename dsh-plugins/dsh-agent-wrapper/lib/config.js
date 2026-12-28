// Plugin configuration helpers: defaults, validation and public projection.

export const DEFAULTS = Object.freeze({
  provider: 'ollama',
  endpoint: 'http://localhost:11434',
  model: 'qwen3.5:9b',
  apiKey: '',
  timeoutSecs: 120,
  temperature: 0.7,
  candidateCount: 3,
  mode: 'dev',
  includeAgentContext: true,
  autoIdle: false,
});

export const CONFIG_KEYS = Object.freeze(Object.keys(DEFAULTS));

function readField(refs, key) {
  const value = refs ? refs[key] : undefined;
  if (value && typeof value.get === 'function') return value.get();
  return value ?? DEFAULTS[key];
}

export function readConfig(refs) {
  const provider = String(readField(refs, 'provider') ?? DEFAULTS.provider).trim().toLowerCase();
  const mode = String(readField(refs, 'mode') ?? DEFAULTS.mode).trim().toLowerCase();
  const candidateCount = Number(readField(refs, 'candidateCount'));
  const timeoutSecs = Number(readField(refs, 'timeoutSecs'));
  const temperature = Number(readField(refs, 'temperature'));
  return {
    provider: provider === 'openai' ? 'openai' : 'ollama',
    endpoint: String(readField(refs, 'endpoint') ?? DEFAULTS.endpoint),
    model: String(readField(refs, 'model') ?? DEFAULTS.model),
    apiKey: String(readField(refs, 'apiKey') ?? ''),
    timeoutSecs: Number.isFinite(timeoutSecs) && timeoutSecs > 0 ? timeoutSecs : DEFAULTS.timeoutSecs,
    temperature: Number.isFinite(temperature) ? temperature : DEFAULTS.temperature,
    candidateCount: Number.isInteger(candidateCount) && candidateCount >= 1 && candidateCount <= 9
      ? candidateCount
      : DEFAULTS.candidateCount,
    mode: ['dev', 'image', 'general'].includes(mode) ? mode : DEFAULTS.mode,
    includeAgentContext: Boolean(readField(refs, 'includeAgentContext')),
    autoIdle: Boolean(readField(refs, 'autoIdle')),
  };
}

export function applyConfigPatch(current, patch) {
  if (!patch || typeof patch !== 'object' || Array.isArray(patch)) {
    throw new Error('configuration patch must be a JSON object');
  }
  const next = { ...current };
  const changed = [];
  if ('provider' in patch) {
    const provider = String(patch.provider ?? '').trim().toLowerCase();
    if (provider !== 'ollama' && provider !== 'openai') {
      throw new Error('provider must be "ollama" or "openai"');
    }
    next.provider = provider;
    changed.push('provider');
  }
  if ('endpoint' in patch) {
    const endpoint = String(patch.endpoint ?? '').trim().replace(/\/+$/, '');
    if (!/^https?:\/\//i.test(endpoint)) {
      throw new Error('endpoint must start with http:// or https://');
    }
    next.endpoint = endpoint;
    changed.push('endpoint');
  }
  if ('model' in patch) {
    const model = String(patch.model ?? '').trim();
    if (!model) throw new Error('model must not be empty');
    next.model = model;
    changed.push('model');
  }
  if ('apiKey' in patch) {
    if (patch.apiKey !== null && typeof patch.apiKey !== 'string') {
      throw new Error('apiKey must be a string');
    }
    next.apiKey = typeof patch.apiKey === 'string' ? patch.apiKey.trim() : '';
    changed.push('apiKey');
  }
  if ('timeoutSecs' in patch) {
    const value = Number(patch.timeoutSecs);
    if (!Number.isFinite(value) || value <= 0 || value > 3600) {
      throw new Error('timeoutSecs must be between 1 and 3600');
    }
    next.timeoutSecs = Math.round(value);
    changed.push('timeoutSecs');
  }
  if ('temperature' in patch) {
    const value = Number(patch.temperature);
    if (!Number.isFinite(value) || value < 0 || value > 2) {
      throw new Error('temperature must be between 0 and 2');
    }
    next.temperature = value;
    changed.push('temperature');
  }
  if ('candidateCount' in patch) {
    const value = Number(patch.candidateCount);
    if (!Number.isInteger(value) || value < 1 || value > 9) {
      throw new Error('candidateCount must be an integer between 1 and 9');
    }
    next.candidateCount = value;
    changed.push('candidateCount');
  }
  if ('mode' in patch) {
    const mode = String(patch.mode ?? '').trim().toLowerCase();
    if (!['dev', 'image', 'general'].includes(mode)) {
      throw new Error('mode must be dev, image, or general');
    }
    next.mode = mode;
    changed.push('mode');
  }
  if ('includeAgentContext' in patch) {
    next.includeAgentContext = Boolean(patch.includeAgentContext);
    changed.push('includeAgentContext');
  }
  if ('autoIdle' in patch) {
    next.autoIdle = Boolean(patch.autoIdle);
    changed.push('autoIdle');
  }
  if (changed.length === 0) throw new Error('no supported configuration fields were provided');
  return { next, changed };
}

export function publicConfig(config) {
  return {
    provider: config.provider,
    endpoint: config.endpoint,
    model: config.model,
    hasApiKey: Boolean(config.apiKey),
    timeoutSecs: config.timeoutSecs,
    temperature: config.temperature,
    candidateCount: config.candidateCount,
    mode: config.mode,
    includeAgentContext: config.includeAgentContext,
    autoIdle: config.autoIdle,
  };
}
