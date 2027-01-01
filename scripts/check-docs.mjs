import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SKIP_DIRS = new Set(['.git', 'node_modules', 'target', 'dist', 'release', 'gen']);
const TEXT_EXTENSIONS = new Set([
  '.md',
  '.js',
  '.mjs',
  '.rs',
  '.json',
  '.toml',
  '.html',
  '.css',
  '.svg',
  '.yml',
  '.yaml',
  '.lock',
]);

function walk(dir, files = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!SKIP_DIRS.has(entry.name)) walk(path.join(dir, entry.name), files);
    } else if (entry.isFile()) {
      files.push(path.join(dir, entry.name));
    }
  }
  return files;
}

function maskMarkdown(text) {
  const chars = text.split('');
  const lineStarts = [];
  for (let index = 0; index < text.length; index += 1) {
    if (index === 0 || text[index - 1] === '\n') lineStarts.push(index);
  }
  const maskRange = (start, end) => {
    for (let index = start; index < end; index += 1) {
      if (chars[index] !== '\n' && chars[index] !== '\r') chars[index] = ' ';
    }
  };
  let fence = null;
  let previousBlank = true;
  let inIndentedCode = false;
  for (let lineIndex = 0; lineIndex < lineStarts.length; lineIndex += 1) {
    const start = lineStarts[lineIndex];
    const rawEnd = text.indexOf('\n', start);
    const end = rawEnd < 0 ? text.length : rawEnd;
    const line = text.slice(start, end);
    const marker = line.match(/^\s*(`{3,}|~{3,})/)?.[1];
    if (marker) {
      if (!fence) fence = { char: marker[0], length: marker.length };
      else if (marker[0] === fence.char && marker.length >= fence.length) fence = null;
      maskRange(start, end);
      previousBlank = false;
      inIndentedCode = false;
      continue;
    }
    if (fence) {
      maskRange(start, end);
      continue;
    }
    const blank = line.trim() === '';
    const indented = /^(?: {4}|\t)/.test(line);
    if (indented && (previousBlank || inIndentedCode)) inIndentedCode = true;
    else if (!blank) inIndentedCode = false;
    if (inIndentedCode && !blank) maskRange(start, end);
    previousBlank = blank;
  }
  let masked = chars.join('');
  masked = masked.replace(/(`+)([^`\n]*?)\1/g, (code) => code.replace(/[^\n\r]/g, ' '));
  masked = masked.replace(/<!--[\s\S]*?-->/g, (comment) => comment.replace(/[^\n\r]/g, ' '));
  return masked;
}

function inlineText(text) {
  return text
    .replace(/<[^>]*>/g, '')
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/[`*~]/g, '')
    .trim();
}

export function headingAnchors(markdown) {
  const anchors = new Set();
  const counts = new Map();
  for (const match of markdown.matchAll(/<a\s+(?:id|name)="([^"]+)"/g)) {
    anchors.add(match[1]);
  }
  let fence = null;
  for (const line of markdown.split('\n')) {
    const marker = line.match(/^\s*(`{3,}|~{3,})/)?.[1];
    if (marker) {
      if (!fence) fence = { char: marker[0], length: marker.length };
      else if (marker[0] === fence.char && marker.length >= fence.length) fence = null;
      continue;
    }
    if (fence) continue;
    const heading = line.match(/^#{1,6}\s+(.+?)\s*#*$/);
    if (!heading) continue;
    const base = inlineText(heading[1])
      .toLowerCase()
      .replace(/[^\p{L}\p{N}\p{M}\s_-]/gu, '')
      .replace(/\s/g, '-');
    const seen = counts.get(base) ?? 0;
    counts.set(base, seen + 1);
    anchors.add(seen === 0 ? base : `${base}-${seen}`);
  }
  return anchors;
}

function decodeTarget(raw) {
  let target = raw.trim();
  if (target.startsWith('<') && target.endsWith('>')) target = target.slice(1, -1);
  const titled = target.match(/^(\S+)\s+["'(].*$/);
  if (titled) target = titled[1];
  return target;
}

function safeDecode(value) {
  try {
    return decodeURIComponent(value);
  } catch {
    return null;
  }
}

export function checkMarkdown(rootDir, relativeFile) {
  const markdown = fs.readFileSync(path.join(rootDir, relativeFile), 'utf8');
  const masked = maskMarkdown(markdown);
  const anchors = headingAnchors(markdown);
  const links = [];
  for (const match of masked.matchAll(/!?\[[^\]]*\]\(([^)\n]+)\)/g)) {
    links.push({ raw: decodeTarget(match[1]), offset: match.index ?? 0 });
  }
  for (const match of masked.matchAll(/^ {0,3}\[[^\]]+\]:\s*(\S+)/gm)) {
    links.push({ raw: decodeTarget(match[1]), offset: match.index ?? 0 });
  }
  const issues = [];
  let checked = 0;
  for (const link of links) {
    const raw = link.raw;
    if (/^(?:https?:|mailto:|tel:|data:)/i.test(raw)) continue;
    const line = markdown.slice(0, link.offset).split('\n').length;
    const hash = raw.indexOf('#');
    const target = hash < 0 ? raw : raw.slice(0, hash);
    const fragment = hash < 0 ? '' : raw.slice(hash + 1);
    if (!target && !fragment) continue;
    let file = markdown;
    if (target) {
      if (target.startsWith('/') || /^[A-Za-z]:[\\/]/.test(target)) {
        issues.push(`${relativeFile}:${line}: link must be relative: ${raw}`);
        continue;
      }
      let decoded = target;
      try {
        decoded = decodeURIComponent(target);
      } catch {
        issues.push(`${relativeFile}:${line}: malformed percent-encoding: ${raw}`);
        continue;
      }
      const resolved = path.resolve(path.dirname(path.join(rootDir, relativeFile)), decoded);
      const relative = path.relative(rootDir, resolved);
      if (relative.startsWith('..') || path.isAbsolute(relative)) {
        issues.push(`${relativeFile}:${line}: link escapes the repository: ${raw}`);
        continue;
      }
      if (!fs.existsSync(resolved)) {
        issues.push(`${relativeFile}:${line}: missing link target: ${raw}`);
        continue;
      }
      checked += 1;
      if (fragment && fs.statSync(resolved).isFile() && resolved.endsWith('.md')) {
        const targetAnchors = headingAnchors(fs.readFileSync(resolved, 'utf8'));
        const anchor = safeDecode(fragment);
        if (anchor === null) {
          issues.push(`${relativeFile}:${line}: malformed fragment encoding: ${raw}`);
        } else if (!targetAnchors.has(anchor)) {
          issues.push(`${relativeFile}:${line}: missing heading anchor: ${raw}`);
        }
      }
      continue;
    }
    checked += 1;
    const anchor = safeDecode(fragment);
    if (anchor === null) {
      issues.push(`${relativeFile}:${line}: malformed fragment encoding: ${raw}`);
    } else if (!anchors.has(anchor)) {
      issues.push(`${relativeFile}:${line}: missing local heading anchor: ${raw}`);
    }
  }
  return { checked, issues };
}

export function checkRepositoryDocs(rootDir = root) {
  const files = new Set(walk(rootDir));
  try {
    const result = spawnSync('git', ['-C', rootDir, 'ls-files', '-z'], { encoding: 'utf8' });
    if (result.status === 0) {
      for (const relative of result.stdout.split('\0').filter(Boolean)) {
        const tracked = path.join(rootDir, ...relative.split('/'));
        if (fs.existsSync(tracked)) files.add(tracked);
      }
    }
  } catch {
    // Non-git fixtures are scanned from disk only.
  }
  const markdownFiles = [...files]
    .filter((file) => file.endsWith('.md'))
    .map((file) => path.relative(rootDir, file).replaceAll('\\', '/'))
    .sort();
  const issues = [];
  let links = 0;
  for (const file of markdownFiles) {
    const result = checkMarkdown(rootDir, file);
    links += result.checked;
    issues.push(...result.issues);
  }
  let textFiles = 0;
  for (const file of files) {
    const knownText = TEXT_EXTENSIONS.has(path.extname(file).toLowerCase());
    const knownName = ['LICENSE', '.gitignore', '.gitattributes'].includes(path.basename(file));
    if (!knownText && !knownName) continue;
    if (!fs.existsSync(file)) continue;
    const bytes = fs.readFileSync(file);
    if (bytes.subarray(0, 8192).includes(0)) continue;
    textFiles += 1;
    if (bytes.includes(0x0d)) {
      issues.push(
        `${path.relative(rootDir, file).replaceAll('\\', '/')}: line endings must be LF`,
      );
    }
  }
  return { markdownFiles: markdownFiles.length, links, textFiles, issues };
}

export function main() {
  const result = checkRepositoryDocs(root);
  if (result.issues.length > 0) {
    for (const issue of result.issues) console.error(`docs: ${issue}`);
    process.exitCode = 1;
    return;
  }
  console.log(
    `Docs OK: ${result.markdownFiles} Markdown files, ${result.links} local links; ${result.textFiles} text files use LF.`,
  );
}

const entry = process.argv[1];
if (entry && fileURLToPath(import.meta.url) === path.resolve(entry)) {
  main();
}
