import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

function read(rootDir, relativePath) {
  return fs.readFileSync(path.join(rootDir, relativePath), 'utf8');
}

function section(text, heading) {
  const start = text.indexOf(`[${heading}]`);
  if (start < 0) return '';
  const rest = text.slice(start + heading.length + 2);
  const end = rest.search(/^\[/m);
  return end < 0 ? rest : rest.slice(0, end);
}

export function parseCargoPackageVersion(toml) {
  return section(toml, 'package').match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? null;
}

export function parseCargoLockVersion(lock, packageName) {
  for (const block of lock.split('[[package]]').slice(1)) {
    if (block.match(/^name\s*=\s*"([^"]+)"/m)?.[1] === packageName) {
      return block.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? null;
    }
  }
  return null;
}

function readJson(rootDir, relativePath, issues) {
  try {
    return JSON.parse(read(rootDir, relativePath));
  } catch (error) {
    issues.push(`${relativePath}: ${error.message}`);
    return null;
  }
}

function walkFiles(dir, accept) {
  const files = [];
  if (!fs.existsSync(dir)) return files;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) files.push(...walkFiles(full, accept));
    else if (accept(entry.name)) files.push(full);
  }
  return files;
}

function hasEnabledZoomHotkey(value) {
  if (!value || typeof value !== 'object') return false;
  return Object.entries(value).some(
    ([key, child]) =>
      ((key === 'zoomHotkeysEnabled' || key === 'zoom_hotkeys_enabled') && child !== false) ||
      hasEnabledZoomHotkey(child),
  );
}

export function checkRepositoryContracts(rootDir = root) {
  const issues = [];
  const cargo = read(rootDir, 'src-tauri/Cargo.toml');
  const version = parseCargoPackageVersion(cargo);
  if (!version || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) {
    issues.push('src-tauri/Cargo.toml: [package].version must be SemVer');
  }
  const lockVersion = parseCargoLockVersion(
    read(rootDir, 'src-tauri/Cargo.lock'),
    'deepseek-chat',
  );
  if (version && lockVersion !== version) {
    issues.push(
      `src-tauri/Cargo.lock: deepseek-chat version ${lockVersion ?? '<missing>'} != Cargo.toml ${version}`,
    );
  }

  const pkg = readJson(rootDir, 'package.json', issues);
  if (pkg && 'version' in pkg) {
    issues.push('package.json: must not duplicate the application version');
  }
  const configFiles = fs
    .readdirSync(path.join(rootDir, 'src-tauri'))
    .filter((name) => /^tauri(?:\.[^.]+)?\.conf\.json$/.test(name))
    .sort();
  for (const name of configFiles) {
    const relative = `src-tauri/${name}`;
    const config = readJson(rootDir, relative, issues);
    if (!config) continue;
    if ('version' in config) {
      issues.push(`${relative}: must not duplicate the application version`);
    }
    if (hasEnabledZoomHotkey(config)) {
      issues.push(`${relative}: native zoom hotkeys stay disabled`);
    }
    if (config.app?.security && 'capabilities' in config.app.security) {
      issues.push(`${relative}: inline capabilities are forbidden; declare zero-permission JSON files only`);
    }
  }

  const capabilitiesDir = path.join(rootDir, 'src-tauri/capabilities');
  const capabilityFiles = walkFiles(capabilitiesDir, () => true)
    .map((file) => path.relative(rootDir, file).replaceAll('\\', '/'))
    .sort();
  if (capabilityFiles.length === 0) {
    issues.push('src-tauri/capabilities: no capability files found');
  }
  for (const relative of capabilityFiles) {
    if (!relative.endsWith('.json')) {
      issues.push(`${relative}: unsupported capability format; only validated JSON is allowed`);
      continue;
    }
    const capability = readJson(rootDir, relative, issues);
    if (!capability) continue;
    if (
      JSON.stringify(capability.windows) !== JSON.stringify(['settings']) ||
      !Array.isArray(capability.permissions) ||
      capability.permissions.length > 0
    ) {
      issues.push(`${relative}: only the settings window may be granted, with zero permissions`);
    }
    const unexpected = Object.keys(capability).filter(
      (key) => !['$schema', 'identifier', 'description', 'windows', 'permissions'].includes(key),
    );
    if (unexpected.length > 0) {
      issues.push(`${relative}: unexpected capability keys: ${unexpected.join(', ')}`);
    }
  }

  const rustDir = path.join(rootDir, 'src-tauri/src');
  for (const file of walkFiles(rustDir, (name) => name.endsWith('.rs'))) {
    if (/zoom_hotkeys_enabled\s*\(/.test(fs.readFileSync(file, 'utf8'))) {
      issues.push(`${path.relative(rootDir, file).replaceAll('\\', '/')}: native zoom hotkeys stay disabled`);
    }
  }

  const mac = readJson(rootDir, 'src-tauri/tauri.macos.conf.json', issues);
  if (mac) {
    const bundle = mac.bundle ?? {};
    if (bundle.macOS?.minimumSystemVersion !== '13.2') {
      issues.push('src-tauri/tauri.macos.conf.json: minimum macOS version must be 13.2');
    }
    const targets = new Set(bundle.targets ?? []);
    if (!targets.has('app') || !targets.has('dmg')) {
      issues.push('src-tauri/tauri.macos.conf.json: macOS bundles must include app and dmg');
    }
  }
  const scriptsDir = path.join(rootDir, 'scripts');
  if (fs.existsSync(scriptsDir)) {
    const testFiles = fs
      .readdirSync(scriptsDir)
      .filter((name) => name.endsWith('.test.mjs'))
      .sort();
    for (const workflow of ['.github/workflows/ci.yml', '.github/workflows/quality.yml']) {
      const contents = read(rootDir, workflow);
      for (const testFile of testFiles) {
        if (!contents.includes(`scripts/${testFile}`)) {
          issues.push(`${workflow}: does not run scripts/${testFile}`);
        }
      }
    }
  }
  return issues;
}

export function main() {
  const issues = checkRepositoryContracts(root);
  if (issues.length > 0) {
    for (const issue of issues) console.error(`contract: ${issue}`);
    process.exitCode = 1;
    return;
  }
  console.log(
    `Repository contracts OK: version ${parseCargoPackageVersion(read(root, 'src-tauri/Cargo.toml'))}, settings-only zero-permission capability, macOS 13.2 app+dmg.`,
  );
}

const entry = process.argv[1];
if (entry && fileURLToPath(import.meta.url) === path.resolve(entry)) {
  main();
}
