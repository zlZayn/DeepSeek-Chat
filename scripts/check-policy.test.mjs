import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

import {
  AREA_SCOPES,
  COMMIT_TYPES,
  PR_TYPES,
  checkPrPolicy,
  parseCommitMessage,
  parseCommitSubject,
  readCommitSubjects,
  validateCommitSubjects,
} from './check-policy.mjs';

test('accepts conventional commit headers and skips comment lines', () => {
  assert.deepEqual(parseCommitSubject('fix(downloads): keep card order'), {
    type: 'fix',
    scope: 'downloads',
    summary: 'keep card order',
    errors: [],
  });
  assert.equal(parseCommitMessage('\n# comment\n\ndocs(repo): prune prose\n\nbody'), 'docs(repo): prune prose');
  assert.deepEqual(validateCommitSubjects(['test(repo): cover policy', 'docs(repo): audit']), []);
  assert.deepEqual(parseCommitSubject('ci(repo): cache cargo').errors, []);
});

test('rejects malformed headers, missing scope, unknown type, and empty summary', () => {
  for (const subject of [
    'fix: missing scope',
    'fix(downloads):missing space',
    'fix(downloads): ',
    'Fix(downloads): uppercase',
    'unknown(repo): bad type',
    'fix(Bad_Scope): bad scope',
  ]) {
    assert.ok(parseCommitSubject(subject).errors.length > 0, subject);
  }
});

test('accepts a PR with the real space-separated labels and finer module scopes', () => {
  assert.deepEqual(
    checkPrPolicy('fix(downloads): keep card order', ['type: fix', 'area: downloads']),
    [],
  );
  assert.deepEqual(
    checkPrPolicy('docs(repo): audit prose', ['type: docs', 'area: repo', 'needs: manual-qa']),
    [],
  );
  for (const [title, label] of [
    ['fix(zoom): keep signal', 'area: injected'],
    ['fix(window): wait for destroy', 'area: lifecycle'],
    ['fix(theme): whitelist colors', 'area: titlebar'],
    ['fix(diagnostics): rotate log', 'area: lifecycle'],
    ['docs(readme): add preview', 'area: repo'],
  ]) {
    assert.deepEqual(
      checkPrPolicy(title, ['type: ' + title.split('(')[0], label]),
      [],
      title,
    );
  }
});

test('rejects missing, duplicate, or mismatched type labels', () => {
  assert.ok(
    checkPrPolicy('fix(downloads): x', ['area: downloads']).some((issue) =>
      issue.includes('exactly one'),
    ),
  );
  assert.ok(
    checkPrPolicy('fix(downloads): x', ['type: fix', 'type: docs', 'area: downloads']).some((issue) =>
      issue.includes('exactly one'),
    ),
  );
  assert.ok(
    checkPrPolicy('fix(downloads): x', ['type: docs', 'area: downloads']).some((issue) =>
      issue.includes('does not match'),
    ),
  );
});

test('rejects missing area, wrong area for scope, and unsupported scopes', () => {
  assert.ok(
    checkPrPolicy('fix(downloads): x', ['type: fix']).some((issue) =>
      issue.includes('at least one area'),
    ),
  );
  assert.ok(
    checkPrPolicy('fix(downloads): x', ['type: fix', 'area: settings']).some((issue) =>
      issue.includes('needs one of'),
    ),
  );
  assert.ok(
    checkPrPolicy('fix(unknown): x', ['type: fix', 'area: repo']).some((issue) =>
      issue.includes('unsupported PR scope'),
    ),
  );
});

test('PR and commit types and area taxonomy stay aligned with repository labels', () => {
  assert.deepEqual(PR_TYPES, ['build', 'chore', 'docs', 'feat', 'fix', 'refactor', 'test']);
  assert.deepEqual(COMMIT_TYPES, [...PR_TYPES, 'ci', 'perf', 'revert', 'style']);
  assert.deepEqual(Object.keys(AREA_SCOPES).sort(), [
    'downloads',
    'i18n',
    'injected',
    'lifecycle',
    'repo',
    'security',
    'settings',
    'titlebar',
  ]);
  for (const [scope, areas] of Object.entries(AREA_SCOPES)) {
    assert.ok(areas.length > 0, scope);
    assert.equal(new Set(areas).size, areas.length, scope);
  }
});

function git(cwd, args) {
  const result = spawnSync('git', args, { cwd, encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.trim();
}

test('commit range checks validate commits and fall back to HEAD for zero or missing bases', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'dsc-policy-'));
  git(dir, ['init']);
  git(dir, ['config', 'user.email', 'test@example.com']);
  git(dir, ['config', 'user.name', 'Test']);
  fs.writeFileSync(path.join(dir, 'a'), 'a');
  git(dir, ['add', 'a']);
  git(dir, ['commit', '-m', 'docs(repo): first']);
  const first = git(dir, ['rev-parse', 'HEAD']);
  fs.writeFileSync(path.join(dir, 'a'), 'b');
  git(dir, ['add', 'a']);
  git(dir, ['commit', '-m', 'fix(downloads): second']);
  const second = git(dir, ['rev-parse', 'HEAD']);
  assert.deepEqual(readCommitSubjects(first, second, dir), ['fix(downloads): second']);
  assert.deepEqual(readCommitSubjects('0'.repeat(40), second, dir), ['fix(downloads): second']);
  assert.deepEqual(readCommitSubjects('f'.repeat(40), second, dir), ['fix(downloads): second']);
});
