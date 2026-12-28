// Session context association: recent DSH conversation text plus local git
// state. Mirrors the optional context association of agent-wrapper, adapted
// from Claude Code transcripts to the active DSH Session.

import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { truncateChars } from './util.js';

const execFileAsync = promisify(execFile);

function contentText(content) {
  if (typeof content === 'string') return content.trim();
  if (!Array.isArray(content)) return '';
  const parts = [];
  for (const block of content) {
    if (block && typeof block === 'object' && block.type === 'text' && typeof block.text === 'string') {
      const text = block.text.trim();
      if (text) parts.push(text);
    }
  }
  return parts.join('\n\n').trim();
}

function recentConversation(session) {
  let messages;
  try {
    messages = session.deriveMessages();
  } catch {
    return '';
  }
  if (!Array.isArray(messages)) return '';
  const parts = [];
  for (const message of messages.slice(-8)) {
    if (!message || (message.role !== 'user' && message.role !== 'assistant')) continue;
    const text = contentText(message.content);
    if (!text) continue;
    const speaker = message.role === 'user' ? 'User' : 'Assistant';
    parts.push(`${speaker}: ${truncateChars(text, 1200)}`);
  }
  if (parts.length === 0) return '';
  return truncateChars(parts.slice(-4).join('\n\n'), 4000);
}

async function runGit(cwd, args) {
  try {
    const { stdout } = await execFileAsync('git', ['-C', cwd, ...args], {
      timeout: 1500,
      maxBuffer: 64 * 1024,
      encoding: 'utf8',
      windowsHide: true,
    });
    return String(stdout).trim();
  } catch {
    return '';
  }
}

async function gitState(cwd) {
  const [branch, status] = await Promise.all([
    runGit(cwd, ['branch', '--show-current']),
    runGit(cwd, ['status', '--short', '--branch']),
  ]);
  if (!branch && !status) return '';
  const lines = ['[Git]'];
  lines.push(`branch: ${branch || '(detached or unavailable)'}`);
  if (status) lines.push(`status:\n${truncateChars(status, 1500)}`);
  return lines.join('\n');
}

/**
 * Collect the context that is sent to the enhancement model when context
 * association is enabled. Returns an empty string when nothing is available.
 * @param ctx - Host Cordis context providing optional agents and workingDirectory services.
 * @param sessionId - Session identifier supplied by the Client route or tool caller.
 */
export async function collectSessionContext(ctx, sessionId) {
  const sections = [];
  const agent = sessionId ? ctx.get('agents')?.get(sessionId) : undefined;
  const session = agent?.session;
  let cwd;
  try {
    const workingDirectory = ctx.get('workingDirectory');
    if (session && workingDirectory) cwd = workingDirectory.get(session);
    if (!cwd && session?.header?.cwd) cwd = session.header.cwd;
  } catch {
    cwd = undefined;
  }
  if (cwd) {
    const git = await gitState(cwd);
    sections.push(`[Project]\ncwd: ${cwd}${git ? `\n\n${git}` : ''}`);
  }
  if (session) {
    const conversation = recentConversation(session);
    if (conversation) sections.push(`[Recent conversation]\n${conversation}`);
  }
  return sections.join('\n\n').trim();
}
