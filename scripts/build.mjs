#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const manifest = path.join(root, 'src-tauri', 'Cargo.toml');
const tauriCli = path.join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
const TARGET_PATTERN = /^[A-Za-z0-9][A-Za-z0-9_.-]*$/;
const INSTALLER_SUFFIXES = ['.exe', '.dmg', '.AppImage'];

const BUNDLES = {
  win32: { bundles: 'nsis', dir: path.join('release', 'bundle', 'nsis') },
  darwin: { bundles: 'app,dmg', dir: path.join('release', 'bundle', 'dmg') },
  linux: { bundles: 'appimage', dir: path.join('release', 'bundle', 'appimage') },
};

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

function run(command, args, { env = process.env, label = command } = {}) {
  const result = spawnSync(command, args, { cwd: root, env, stdio: 'inherit' });
  childError(result, label);
}

function assertCargo() {
  const result = spawnSync('cargo', ['--version'], { cwd: root, stdio: 'ignore' });
  if (result.error || result.status !== 0) {
    throw new Error('cargo not found on PATH (install the Rust toolchain)');
  }
}

function runTauri(args, env = process.env) {
  if (!fs.existsSync(tauriCli)) {
    throw new Error(`Tauri CLI not found at ${tauriCli} (run npm install first)`);
  }
  run(process.execPath, [tauriCli, ...args], { env, label: 'tauri' });
}

function collectScriptFiles(dir) {
  const files = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...collectScriptFiles(full));
    } else if (entry.isFile() && /\.(?:js|mjs)$/.test(entry.name)) {
      files.push(full);
    }
  }
  return files;
}

function checkJs() {
  const files = [
    ...collectScriptFiles(path.join(root, 'src')),
    ...collectScriptFiles(path.join(root, 'scripts')),
  ].sort();
  if (files.length === 0) {
    throw new Error('No JavaScript files found under src or scripts');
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

export function isInstallerForVersion(platform, name, version) {
  const versionSegment = `_${version}_`;
  switch (platform) {
    case 'win32':
      return name.includes(versionSegment) && name.endsWith('-setup.exe');
    case 'darwin':
      return name.includes(versionSegment) && name.endsWith('.dmg');
    case 'linux':
      return name.includes(versionSegment) && name.endsWith('.AppImage');
    default:
      return false;
  }
}

export function isInstallerArtifact(name) {
  const lower = name.toLowerCase();
  return INSTALLER_SUFFIXES.some((suffix) => lower.endsWith(suffix.toLowerCase()));
}

export function selectInstaller({ platform, version, files, startedAtMs }) {
  return (
    files
      .filter((entry) => isInstallerForVersion(platform, entry.name, version))
      .filter((entry) => entry.mtimeMs >= startedAtMs - 2000)
      .sort((a, b) => b.mtimeMs - a.mtimeMs)[0] ?? null
  );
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
  const files = entries
    .filter(
      (entry) =>
        entry.isFile() && isInstallerForVersion(process.platform, entry.name, version),
    )
    .map((entry) => {
      const file = path.join(bundleDir, entry.name);
      return { file, name: entry.name, mtimeMs: fs.statSync(file).mtimeMs };
    });
  const installer = selectInstaller({
    platform: process.platform,
    version,
    files,
    startedAtMs: buildStarted,
  });
  if (!installer) {
    throw new Error(
      `No installer for version ${version} found in ${bundleDir} (built after ${new Date(buildStarted).toISOString()})`,
    );
  }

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
    .filter((name) => name !== installer.name && isInstallerArtifact(name))
    .sort();
  if (others.length > 0) {
    console.log('Other installers already in dist (left untouched):');
    for (const name of others) {
      console.log(`  ${name}`);
    }
  }
}

function bundle(args = []) {
  const { help, target } = parseBundleArgs(args);
  if (help) {
    console.log('Usage: node scripts/build.mjs bundle [--target <triple>]');
    return;
  }
  const platform = BUNDLES[process.platform];
  if (!platform) {
    throw new Error(`Unsupported platform for bundle: ${process.platform}`);
  }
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
  const tauriArgs = ['build', '--bundles', platform.bundles];
  if (target) tauriArgs.push('--target', target);
  runTauri(tauriArgs, env);
  archiveBundle(platform, buildStarted, target);
}

export function parseBundleArgs(args) {
  let target = null;
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    if (arg === '--help' || arg === '-h') {
      if (args.length > 1) {
        throw new Error(`${arg} cannot be combined with other arguments`);
      }
      return { help: true, target: null };
    }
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
      throw new Error(`Unknown bundle option: ${arg}`);
    }
    if (target) {
      throw new Error('Duplicate --target');
    }
    if (!TARGET_PATTERN.test(value)) {
      throw new Error(`Invalid --target value: ${value}`);
    }
    target = value;
  }
  return { help: false, target };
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
      run('cargo', ['test', '--manifest-path', manifest], { label: 'cargo test' });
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

export function main(argv = process.argv.slice(2)) {
  const [task = 'check', ...args] = argv;
  if (task === '--help' || task === '-h') {
    console.log(`Usage: node scripts/build.mjs <${[...TASKS.keys()].join('|')}> [args]`);
    return;
  }
  try {
    const handler = TASKS.get(task);
    if (!handler) {
      throw new Error(
        `Unknown task "${task}". Usage: node scripts/build.mjs <${[...TASKS.keys()].join('|')}>`,
      );
    }
    process.chdir(root);
    handler(args);
  } catch (error) {
    console.error(`Error: ${error?.message ?? error}`);
    process.exitCode = Number.isInteger(error?.exitCode) ? error.exitCode : 1;
  }
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(path.resolve(entry)).href) {
  main();
}
