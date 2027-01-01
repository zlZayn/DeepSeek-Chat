import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

export const PR_TYPES = ['build', 'chore', 'docs', 'feat', 'fix', 'refactor', 'test'];
export const COMMIT_TYPES = [...PR_TYPES, 'ci', 'perf', 'revert', 'style'];

// These words are the repository's area labels plus finer module scopes that
// belong to them. One module word may belong to more than one area.
export const AREA_SCOPES = {
  downloads: ['downloads', 'download', 'overlay', 'file-icon', 'notice'],
  i18n: ['i18n', 'language', 'languages', 'localization', 'copy', 'translation'],
  injected: ['injected', 'inject', 'zoom', 'theme', 'links', 'focus', 'activity'],
  lifecycle: [
    'lifecycle',
    'window',
    'window-drag',
    'popover',
    'settings-window',
    'tray',
    'hotkey',
    'hotkeys',
    'idle',
    'idle-evict',
    'startup',
    'macos',
    'macos-menu',
    'menu',
    'diagnostics',
  ],
  repo: [
    'repo',
    'docs',
    'documentation',
    'agents',
    'readme',
    'license',
    'build',
    'ci',
    'scripts',
    'contracts',
    'contract',
    'quality',
    'release',
    'version',
    'branding',
    'tooling',
    'rust',
  ],
  security: ['security', 'capability', 'capabilities', 'navigation', 'permissions', 'ipc'],
  settings: ['settings', 'commands', 'dto', 'tokens', 'ui', 'persistence', 'autostart', 'url'],
  titlebar: ['titlebar', 'theme', 'logo', 'icons', 'window-controls'],
};

function areasForScope(scope) {
  return Object.entries(AREA_SCOPES)
    .filter(([, scopes]) => scopes.includes(scope))
    .map(([area]) => area);
}

export function parseCommitSubject(subject, types = COMMIT_TYPES) {
  const match = subject.trim().match(/^([a-z]+)\(([a-z0-9]+(?:-[a-z0-9]+)*)\): (\S.*)$/);
  if (!match) return { errors: ['expected `<type>(<scope>): <summary>`'] };
  const [, type, scope, summary] = match;
  const errors = [];
  if (!types.includes(type)) errors.push(`unsupported type "${type}"`);
  if (!summary.trim()) errors.push('summary is empty');
  return { type, scope, summary, errors };
}

export function parseCommitMessage(message) {
  const lines = message.replace(/^\uFEFF/, '').split(/\r?\n/);
  return lines.find((line) => line.trim() !== '' && !line.startsWith('#')) ?? '';
}

export function checkPrPolicy(title, labels) {
  const parsed = parseCommitSubject(title, PR_TYPES);
  const errors = [...parsed.errors];
  const names = labels
    .map((label) => (typeof label === 'string' ? label : label?.name))
    .filter((name) => typeof name === 'string');
  if (parsed.errors.length > 0) return errors;
  const typeLabels = names
    .map((name) => name.match(/^type:\s*(.+)$/)?.[1])
    .filter(Boolean);
  const areaLabels = new Set(
    names
      .map((name) => name.match(/^area:\s*(.+)$/)?.[1])
      .filter(Boolean),
  );
  if (typeLabels.length !== 1) {
    errors.push(`PR needs exactly one type: label, found ${typeLabels.length}`);
  } else if (typeLabels[0] !== parsed.type) {
    errors.push(`PR label type: ${typeLabels[0]} does not match title type ${parsed.type}`);
  }
  if (areaLabels.size === 0) errors.push('PR needs at least one area: label');
  const allowedAreas = areasForScope(parsed.scope);
  if (allowedAreas.length === 0) {
    errors.push(`unsupported PR scope "${parsed.scope}"`);
  } else if (!allowedAreas.some((area) => areaLabels.has(area))) {
    errors.push(
      `PR scope "${parsed.scope}" needs one of: ${allowedAreas.map((area) => `area:${area}`).join(', ')}`,
    );
  }
  return errors;
}

export function validateCommitSubjects(subjects) {
  const issues = [];
  for (const subject of subjects) {
    const parsed = parseCommitSubject(subject);
    for (const error of parsed.errors) issues.push(`${subject}: ${error}`);
  }
  return issues;
}

export function readCommitSubjects(base, head, cwd = root) {
  const git = (args) => spawnSync('git', args, { cwd, encoding: 'utf8' });
  if (git(['cat-file', '-e', `${head}^{commit}`]).status !== 0) {
    throw new Error(`unknown commit ${head}`);
  }
  const zero = /^0+$/.test(base ?? '');
  const hasBase = !zero && base && git(['cat-file', '-e', `${base}^{commit}`]).status === 0;
  const args = hasBase
    ? ['log', '--no-merges', '--format=%s', `${base}..${head}`]
    : ['log', '--no-merges', '-n', '1', '--format=%s', head];
  const result = git(args);
  if (result.status !== 0) throw new Error(result.stderr.trim() || 'git log failed');
  if (!hasBase) {
    console.error(`commit policy: base ${base || '<empty>'} unavailable; checking pushed HEAD only`);
  }
  return result.stdout.split(/\r?\n/).filter(Boolean);
}

function report(prefix, issues) {
  if (issues.length === 0) return;
  for (const issue of issues) console.error(`${prefix}: ${issue}`);
  process.exitCode = 1;
}

export function main() {
  const [command, argument] = process.argv.slice(2);
  if (command === 'commit') {
    if (!argument) throw new Error('usage: check-policy.mjs commit <message-file>');
    const subject = parseCommitMessage(fs.readFileSync(argument, 'utf8'));
    report('commit', parseCommitSubject(subject).errors);
    return;
  }
  if (command === 'commits') {
    const head = process.argv[4];
    if (!argument || !head) throw new Error('usage: check-policy.mjs commits <base-sha> <head-sha>');
    report('commit', validateCommitSubjects(readCommitSubjects(argument, head)));
    return;
  }
  if (command === 'pr') {
    const title = process.env.PR_TITLE ?? '';
    let labels;
    try {
      labels = JSON.parse(process.env.PR_LABELS ?? '[]');
    } catch {
      labels = [];
    }
    if (!Array.isArray(labels)) labels = [];
    report('pull request', checkPrPolicy(title, labels));
    return;
  }
  throw new Error('usage: check-policy.mjs commit <file> | commits <base> <head> | pr');
}

const entry = process.argv[1];
if (entry && fileURLToPath(import.meta.url) === path.resolve(entry)) {
  main();
}
