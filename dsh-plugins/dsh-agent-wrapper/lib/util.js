/** Port of agent-wrapper core/src/util.rs helpers shared by the Host modules. */

export function truncateChars(value, maxChars) {
  const text = String(value ?? '');
  const chars = Array.from(text);
  if (chars.length <= maxChars) return text;
  return `${chars.slice(0, maxChars).join('')}\n…[truncated]`;
}
