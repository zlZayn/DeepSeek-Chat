import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

import { checkMarkdown, checkRepositoryDocs, headingAnchors } from './check-docs.mjs';

function fixture(files) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'dsc-docs-'));
  for (const [relative, contents] of Object.entries(files)) {
    const file = path.join(dir, relative);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, contents);
  }
  return dir;
}

test('derives GitHub-style anchors including Chinese headings and duplicates', () => {
  const anchors = headingAnchors(
    '# 标题 A\n## 子节 A\n## 子节 A\n<a id="manual"></a>\n',
  );
  assert.ok(anchors.has('标题-a'));
  assert.ok(anchors.has('子节-a'));
  assert.ok(anchors.has('子节-a-1'));
  assert.ok(anchors.has('manual'));
  assert.ok(headingAnchors('## foo_bar').has('foo_bar'));
});

test('validates relative links, images, explicit references and anchors', () => {
  const dir = fixture({
    'docs/guide.md': '# Guide\n## Setup\n<a id="custom"></a>\n',
    'docs/index.md': [
      '# Index',
      '[guide](guide.md#setup)',
      '[custom](guide.md#custom)',
      '[self](#index)',
      '![image](../assets/pixel.svg)',
      '[external](https://example.com/nope)',
      '[ref]: guide.md',
      '`[ignored](missing.md)`',
      '```md',
      '[ignored](missing.md)',
      '```',
      '',
    ].join('\n'),
    'assets/pixel.svg': '<svg/>',
  });
  const result = checkMarkdown(dir, 'docs/index.md');
  assert.deepEqual(result.issues, []);
  assert.equal(result.checked, 5);
});

test('reports broken targets, missing anchors, absolute paths and escapes', () => {
  const dir = fixture({
    'docs/guide.md': '# Guide\n',
    'docs/index.md': [
      '[missing](missing.md)',
      '[anchor](guide.md#missing)',
      '[local](#missing)',
      '[absolute](/docs/guide.md)',
      '[escape](../../outside.md)',
      '',
    ].join('\n'),
  });
  const issues = checkMarkdown(dir, 'docs/index.md').issues;
  assert.ok(issues.some((issue) => issue.includes('missing link target')));
  assert.ok(issues.some((issue) => issue.includes('missing heading anchor')));
  assert.ok(issues.some((issue) => issue.includes('missing local heading anchor')));
  assert.ok(issues.some((issue) => issue.includes('link must be relative')));
  assert.ok(issues.some((issue) => issue.includes('link escapes')));
});

test('preserves original line numbers and ignores comments and indented code', () => {
  const dir = fixture({
    'docs/page.md': [
      '# Page', // line 1
      '', // 2
      '[ok](#page)', // 3
      '', // 4
      '```', // 5
      '[ignored](missing.md)', // 6
      '```', // 7
      '[missing](gone.md)', // 8
      '', // 9
      '<!--', // 10
      '[ignored](missing.md)', // 11
      '-->', // 12
      '', // 13
      '    [ignored](missing.md)', // 14
      '', // 15
      '[missing](also-gone.md)', // 16
      '[bad anchor](page.md#bad%)', // 17
      '',
    ].join('\n'),
  });
  const { issues } = checkMarkdown(dir, 'docs/page.md');
  assert.equal(issues.length, 3);
  assert.match(issues[0], /docs\/page\.md:8:/);
  assert.match(issues[1], /docs\/page\.md:16:/);
  assert.match(issues[2], /docs\/page\.md:17: malformed fragment/);
});

test('rejects CRLF text while ignoring generated directories and binary extensions', () => {
  const dir = fixture({
    'AGENTS.md': '# Rules\n',
    'node_modules/pkg/readme.md': '# ignored\r\n',
    'assets/image.png': 'ff\r\n',
  });
  assert.deepEqual(checkRepositoryDocs(dir).issues, []);
  fs.writeFileSync(path.join(dir, 'src.js'), 'const x = 1;\r\n');
  const issues = checkRepositoryDocs(dir).issues;
  assert.equal(issues.length, 1);
  assert.match(issues[0], /line endings must be LF/);
  fs.writeFileSync(path.join(dir, 'LICENSE'), 'MIT\r\n');
  assert.equal(checkRepositoryDocs(dir).issues.length, 2);
  fs.writeFileSync(path.join(dir, 'Cargo.lock'), 'version = 4\r\n');
  assert.equal(checkRepositoryDocs(dir).issues.length, 3);
});

test('closes fences only on equal-or-longer markers and masks inline code before comments', () => {
  const dir = fixture({
    'docs/page.md': [
      '# Page',
      '````md',
      '```',
      '[ignored](missing.md)',
      '````',
      '`<!--` then [missing](gone.md) and `-->`',
      '',
    ].join('\n'),
  });
  const { issues } = checkMarkdown(dir, 'docs/page.md');
  assert.equal(issues.length, 1);
  assert.match(issues[0], /missing link target: gone\.md/);
});

test('ignores tracked documentation deleted from the working tree', () => {
  const dir = fixture({
    'AGENTS.md': '# Rules\n',
    'docs/gone.md': '# Gone\n',
  });
  for (const args of [
    ['init'],
    ['config', 'user.email', 'test@example.com'],
    ['config', 'user.name', 'Test'],
    ['add', 'AGENTS.md', 'docs/gone.md'],
  ]) {
    const result = spawnSync('git', args, { cwd: dir, encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
  }
  fs.unlinkSync(path.join(dir, 'docs/gone.md'));
  assert.doesNotThrow(() => checkRepositoryDocs(dir));
  assert.deepEqual(checkRepositoryDocs(dir).issues, []);
});
