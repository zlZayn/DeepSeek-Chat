#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const manifest = path.join(root, 'src-tauri', 'Cargo.toml');
const tauriBin = path.join(
  root,
  'node_modules',
  '.bin',
  process.platform === 'win32' ? 'tauri.cmd' : 'tauri',
);

const BUNDLES = {
  win32: { bundles: 'nsis', dir: path.join('release', 'bundle', 'nsis') },
  darwin: { bundles: 'app,dmg', dir: path.join('release', 'bundle', 'dmg') },
  linux: { bundles: 'appimage', dir: path.join('release', 'bundle', 'appimage') },
};

process.chdir(root);

function childError(result, label) {
  if (result.error) {
    throw new Error(`${label} failed to start: ${result.error.message}`);
  }
  if (result.status !== 0) {
    const reason =
      result.status === null ? `signal ${result.signal ?? 'unknown'}` : `exit ${result.status}`;
    const error = new Error(`${label} failed (${reason})`);
    if (typeof result.status === 'number' && result.status !== 0) {
      error.exitCode = result.status;
    }
    throw error;
  }
}

function run(command, args, { env = process.env, label = command, shell = false } = {}) {
  const result = spawnSync(command, args, { cwd: root, env, stdio: 'inherit', shell });
  childError(result, label);
}

function assertCargo() {
  const result = spawnSync('cargo', ['--version'], { cwd: root, stdio: 'ignore' });
  if (result.error || result.status !== 0) {
    throw new Error('cargo not found on PATH (install the Rust toolchain)');
  }
}

function runTauri(args, env = process.env) {
  if (!fs.existsSync(tauriBin)) {
    throw new Error(`Tauri CLI not found at ${tauriBin} (run npm install first)`);
  }
  if (process.platform === 'win32') {
    // .cmd shims need a shell on Windows; the repo path may contain spaces.
    // Arguments are fixed internal tokens with no shell metacharacters.
    const commandLine = `"${tauriBin}" ${args.join(' ')}`;
    run(commandLine, [], { env, label: 'tauri', shell: true });
    return;
  }
  run(tauriBin, args, { env, label: 'tauri' });
}

function collectJsFiles(dir) {
  const files = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...collectJsFiles(full));
    } else if (entry.isFile() && entry.name.endsWith('.js')) {
      files.push(full);
    }
  }
  return files;
}

function checkJs() {
  const files = collectJsFiles(path.join(root, 'src')).sort();
  if (files.length === 0) {
    throw new Error('No JavaScript files found under src');
  }
  for (const file of files) {
    const relative = path.relative(root, file);
    const result = spawnSync(process.execPath, ['--check', file], { cwd: root, stdio: 'inherit' });
    if (result.error) {
      throw new Error(`node --check failed to start for ${relative}: ${result.error.message}`);
    }
    if (result.status !== 0) {
      const error = new Error(`JavaScript syntax check failed: ${relative}`);
      error.exitCode = typeof result.status === 'number' && result.status !== 0 ? result.status : 1;
      throw error;
    }
  }
  console.log(`Checked ${files.length} JavaScript files.`);
}

function readMetadata() {
  const result = spawnSync(
    'cargo',
    ['metadata', '--no-deps', '--format-version', '1', '--manifest-path', manifest],
    { cwd: root, env: process.env, encoding: 'utf8' },
  );
  if (result.error) {
    throw new Error(`cargo metadata failed to start: ${result.error.message}`);
  }
  if (result.status !== 0) {
    if (result.stderr) process.stderr.write(result.stderr);
    const error = new Error(`cargo metadata failed (exit ${result.status})`);
    error.exitCode = typeof result.status === 'number' && result.status !== 0 ? result.status : 1;
    throw error;
  }
  try {
    return JSON.parse(result.stdout);
  } catch (error) {
    throw new Error(`cargo metadata returned invalid JSON: ${error.message}`);
  }
}

function isCurrentInstaller(name, version) {
  switch (process.platform) {
    case 'win32':
      return name.includes(`_${version}_`) && name.endsWith('-setup.exe');
    case 'darwin':
      return name.includes(`_${version}_`) && name.endsWith('.dmg');
    case 'linux':
      return name.includes(version) && name.endsWith('.AppImage');
    default:
      return false;
  }
}

function archiveBundle(platform, buildStarted, target = null) {
  const metadata = readMetadata();
  const targetDir = path.resolve(root, metadata.target_directory);
  const pkg =
    metadata.packages.find((entry) => entry.name === 'deepseek-chat') ?? metadata.packages[0];
  const version = pkg?.version;
  if (!version) {
    throw new Error('Unable to determine package version from cargo metadata');
  }

  const bundleDir = target
    ? path.join(targetDir, target, platform.dir)
    : path.join(targetDir, platform.dir);
  let entries;
  try {
    entries = fs.readdirSync(bundleDir, { withFileTypes: true });
  } catch (error) {
    throw new Error(`Bundle directory not found: ${bundleDir} (${error.code ?? error.message})`);
  }
  const candidates = entries
    .filter((entry) => entry.isFile() && isCurrentInstaller(entry.name, version))
    .map((entry) => {
      const file = path.join(bundleDir, entry.name);
      return { file, name: entry.name, mtimeMs: fs.statSync(file).mtimeMs };
    })
    .filter(({ mtimeMs }) => mtimeMs >= buildStarted - 2000)
    .sort((a, b) => b.mtimeMs - a.mtimeMs);
  if (candidates.length === 0) {
    throw new Error(
      `No installer for version ${version} found in ${bundleDir} (built after ${new Date(buildStarted).toISOString()})`,
    );
  }
  const installer = candidates[0];

  const distDir = path.join(root, 'dist');
  fs.mkdirSync(distDir, { recursive: true });
  const destination = path.join(distDir, installer.name);
  fs.copyFileSync(installer.file, destination);
  const sha256 = createHash('sha256')
    .update(fs.readFileSync(destination))
    .digest('hex')
    .toUpperCase();

  console.log('');
  console.log(`Installer: ${installer.file}`);
  console.log(`Archived:  ${destination}`);
  console.log(`SHA256:    ${sha256}`);

  const others = fs
    .readdirSync(distDir, { withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => entry.name)
    .filter((name) => name !== installer.name && /\.(exe|dmg)$/i.test(name))
    .sort();
  if (others.length > 0) {
    console.log('Other installers already in dist (left untouched):');
    for (const name of others) {
      console.log(`  ${name}`);
    }
  }
}

function bundle() {
  const platform = BUNDLES[process.platform];
  if (!platform) {
    throw new Error(`Unsupported platform for bundle: ${process.platform}`);
  }
  const target = parseTarget(process.argv.slice(3));
  assertCargo();
  const env = {
    ...process.env,
    CARGO_PROFILE_RELEASE_LTO: 'fat',
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '1',
    CARGO_PROFILE_RELEASE_STRIP: 'symbols',
    CARGO_PROFILE_RELEASE_PANIC: 'abort',
  };
  if (process.platform === 'darwin' && !env.APPLE_SIGNING_IDENTITY) {
    env.APPLE_SIGNING_IDENTITY = '-';
  }
  const buildStarted = Date.now();
  const args = ['build', '--bundles', platform.bundles];
  if (target) args.push('--target', target);
  runTauri(args, env);
  archiveBundle(platform, buildStarted, target);
}

function parseTarget(args) {
  let target = null;
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    let value;
    if (arg === '--target') {
      value = args[index + 1];
      index += 1;
      if (!value || value.startsWith('--')) {
        throw new Error('Missing value for --target');
      }
    } else if (arg.startsWith('--target=')) {
      value = arg.slice('--target='.length);
      if (!value) {
        throw new Error('Missing value for --target');
      }
    } else {
      continue;
    }
    if (target) {
      throw new Error('Duplicate --target');
    }
    target = value;
  }
  return target;
}

const TASKS = new Map([
  [
    'check',
    () => {
      assertCargo();
      run('cargo', ['check', '--manifest-path', manifest], { label: 'cargo check' });
    },
  ],
  [
    'test',
    () => {
      assertCargo();
      run('cargo', ['test', '--lib', '--manifest-path', manifest], { label: 'cargo test' });
    },
  ],
  [
    'dev',
    () => {
      assertCargo();
      runTauri(['dev']);
    },
  ],
  [
    'exe',
    () => {
      assertCargo();
      runTauri(['build', '--no-bundle']);
    },
  ],
  ['bundle', bundle],
  ['check-js', checkJs],
]);

const task = process.argv[2] ?? 'check';
try {
  const handler = TASKS.get(task);
  if (!handler) {
    throw new Error(
      `Unknown task "${task}". Usage: node scripts/build.mjs <${[...TASKS.keys()].join('|')}>`,
    );
  }
  handler();
} catch (error) {
  console.error(`Error: ${error?.message ?? error}`);
  process.exitCode = Number.isInteger(error?.exitCode) ? error.exitCode : 1;
}
