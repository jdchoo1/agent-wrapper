// Candidate parser ported from agent-wrapper core/src/enhance.rs (Apache-2.0).

const CANDIDATE_MARKER = '@@CANDIDATE@@';
const END_MARKER = '@@END@@';

export function parseCandidates(content, count) {
  const limit = Math.max(1, Math.min(9, Number(count) || 3));
  const marked = candidatesFromMarkers(content);
  if (marked.length > 0) return marked.slice(0, limit);

  let best = [];
  for (const candidate of jsonCandidates(content)) {
    let value;
    try {
      value = JSON.parse(candidate);
    } catch {
      continue;
    }
    const parsed = candidatesFromValue(value);
    if (parsed.length > best.length) best = parsed;
    if (best.length >= limit) break;
  }

  // Local models often put several `label`/`content` pairs in one object, so
  // JSON.parse keeps only the last duplicate key. Recover every pair.
  if (best.length < limit) {
    const pairs = candidatesFromLabeledPairs(content);
    if (pairs.length > best.length) best = pairs;
  }
  if (best.length > 0) return best.slice(0, limit);

  const fallback = candidatesFromNumberedText(content);
  if (fallback.length > 0) return fallback.slice(0, limit);

  throw new Error('model did not return candidates in a supported format');
}

function jsonCandidates(content) {
  const candidates = [String(content).trim()];
  let rest = String(content);
  while (true) {
    const start = rest.indexOf('```');
    if (start === -1) break;
    let after = rest.slice(start + 3);
    if (after.startsWith('json')) after = after.slice(4);
    if (after.startsWith('\n')) after = after.slice(1);
    const end = after.indexOf('```');
    const length = end === -1 ? after.length : end;
    candidates.push(after.slice(0, length).trim());
    rest = after.slice(length);
    if (!rest) break;
  }
  const text = String(content);
  for (let index = 0; index < text.length; index++) {
    const character = text[index];
    if (character === '{' || character === '[') {
      const length = balancedEnd(text.slice(index), character);
      if (length !== null) candidates.push(text.slice(index, index + length));
    }
  }
  return candidates;
}

function balancedEnd(text, open) {
  const close = open === '{' ? '}' : open === '[' ? ']' : null;
  if (close === null) return null;
  let depth = 0;
  let inString = false;
  let escaped = false;
  for (let index = 0; index < text.length; index++) {
    const character = text[index];
    if (inString) {
      if (escaped) escaped = false;
      else if (character === '\\') escaped = true;
      else if (character === '"') inString = false;
      continue;
    }
    if (character === '"') inString = true;
    else if (character === open) depth++;
    else if (character === close) {
      depth--;
      if (depth === 0) return index + 1;
    }
  }
  return null;
}

function candidatesFromValue(value) {
  let items;
  if (Array.isArray(value)) items = value;
  else if (value && typeof value === 'object' && Array.isArray(value.candidates)) items = value.candidates;
  else {
    const single = candidateFromValue(value, 0);
    return single ? [single] : [];
  }
  return items
    .map((item, index) => candidateFromValue(item, index))
    .filter(Boolean);
}

function candidateFromValue(value, index) {
  if (typeof value === 'string') {
    const content = value.trim();
    if (!content) return null;
    return { label: `方案 ${index + 1}`, content };
  }
  if (!value || typeof value !== 'object') return null;
  const rawContent = value.content ?? value.prompt ?? value.text;
  if (typeof rawContent !== 'string') return null;
  const content = rawContent.trim();
  if (!content) return null;
  const rawLabel = value.label ?? value.name;
  const label = typeof rawLabel === 'string' && rawLabel.trim() ? rawLabel.trim() : `方案 ${index + 1}`;
  return { label, content };
}

function candidatesFromMarkers(content) {
  const candidates = [];
  let current = null;
  for (const line of String(content).split(/\r?\n/)) {
    const trimmed = line.trim();
    const upper = trimmed.toUpperCase();
    if (upper.startsWith(CANDIDATE_MARKER)) {
      pushMarkerCandidate(candidates, current);
      let label = trimmed.slice(CANDIDATE_MARKER.length).trim().replace(/^[:：]+|[:：]+$/g, '').trim();
      if (!label) label = `方案 ${candidates.length + 1}`;
      current = { label, lines: [] };
    } else if (upper.startsWith(END_MARKER)) {
      pushMarkerCandidate(candidates, current);
      current = null;
      break;
    } else if (current) {
      current.lines.push(line);
    }
  }
  pushMarkerCandidate(candidates, current);
  return candidates;
}

function pushMarkerCandidate(candidates, current) {
  if (!current) return;
  const content = current.lines.join('\n').trim();
  if (content) candidates.push({ label: current.label, content });
}

function candidatesFromLabeledPairs(content) {
  const text = String(content);
  const candidates = [];
  let cursor = 0;
  while (true) {
    const offset = text.indexOf('"label"', cursor);
    if (offset === -1) break;
    let position = offset + '"label"'.length;
    position = skipWhitespace(text, position);
    if (text[position] !== ':') {
      cursor = position;
      continue;
    }
    position = skipWhitespace(text, position + 1);
    const labelParsed = jsonStringAt(text, position);
    if (!labelParsed) {
      cursor = position;
      continue;
    }
    const [label, afterLabel] = labelParsed;
    const contentOffset = text.indexOf('"content"', afterLabel);
    if (contentOffset === -1) break;
    let contentPosition = contentOffset + '"content"'.length;
    contentPosition = skipWhitespace(text, contentPosition);
    if (text[contentPosition] !== ':') {
      cursor = contentPosition;
      continue;
    }
    contentPosition = skipWhitespace(text, contentPosition + 1);
    const bodyParsed = jsonStringAt(text, contentPosition);
    if (!bodyParsed) {
      cursor = contentPosition;
      continue;
    }
    const [body, afterBody] = bodyParsed;
    const trimmedLabel = label.trim();
    const trimmedBody = body.trim();
    if (trimmedBody) {
      candidates.push({
        label: trimmedLabel || `方案 ${candidates.length + 1}`,
        content: trimmedBody,
      });
    }
    cursor = afterBody;
  }
  return candidates;
}

function skipWhitespace(text, position) {
  let index = position;
  while (index < text.length && /\s/.test(text[index])) index++;
  return index;
}

function jsonStringAt(text, start) {
  if (text[start] !== '"') return null;
  let escaped = false;
  for (let index = start + 1; index < text.length; index++) {
    const character = text[index];
    if (escaped) escaped = false;
    else if (character === '\\') escaped = true;
    else if (character === '"') {
      try {
        const value = JSON.parse(text.slice(start, index + 1));
        return [value, index + 1];
      } catch {
        return null;
      }
    }
  }
  return null;
}

function candidatesFromNumberedText(content) {
  const candidates = [];
  let current = null;
  for (const line of String(content).split(/\r?\n/)) {
    const trimmed = line.trim();
    let marker = null;
    if (trimmed.startsWith('[')) {
      const close = trimmed.indexOf(']');
      if (close > 0) {
        marker = [trimmed.slice(1, close).trim(), trimmed.slice(close + 1).trim()];
      }
    }
    if (!marker) {
      const dot = trimmed.indexOf('.');
      if (dot > 0) {
        const number = trimmed.slice(0, dot);
        if (/^[0-9]+$/.test(number)) {
          marker = [number.trim(), trimmed.slice(dot + 1).trim()];
        }
      }
    }
    if (marker) {
      if (current) {
        const candidateContent = current.lines.join('\n').trim();
        if (candidateContent) {
          candidates.push({ label: current.label, content: candidateContent });
        }
      }
      const [number, rest] = marker;
      let splitAt = rest.indexOf('：');
      if (splitAt === -1) splitAt = rest.indexOf(':');
      const labelPart = splitAt === -1 ? rest : rest.slice(0, splitAt);
      const firstLine = splitAt === -1 ? null : rest.slice(splitAt + 1);
      let label = labelPart.replace(/^[:：\[\]【】]+|[:：\[\]【】]+$/g, '').trim();
      if (!label) label = `方案 ${number}`;
      const lines = [];
      if (firstLine !== null && firstLine.trim()) lines.push(firstLine.trim());
      current = { label, lines };
    } else if (current) {
      current.lines.push(line);
    }
  }
  if (current) {
    const candidateContent = current.lines.join('\n').trim();
    if (candidateContent) {
      candidates.push({ label: current.label, content: candidateContent });
    }
  }
  return candidates;
}
