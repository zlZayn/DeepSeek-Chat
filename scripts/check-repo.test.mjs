import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';

import {
  checkRepositoryContracts,
  parseCargoLockVersion,
  parseCargoPackageVersion,
} from './check-repo.mjs';

function fixture() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'dsc-contracts-'));
  const write = (relative, value) => {
    const file = path.join(dir, relative);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, typeof value === 'string' ? value : JSON.stringify(value));
  };
  write('src-tauri/Cargo.toml', '[package]\nname = "deepseek-chat"\nversion = "1.2.3"\n');
  write(
    'src-tauri/Cargo.lock',
    '[[package]]\nname = "other"\nversion = "9.9.9"\n\n[[package]]\nname = "deepseek-chat"\nversion = "1.2.3"\n',
  );
  write('package.json', { name: 'deepseek-chat', private: true });
  write('src-tauri/tauri.conf.json', { productName: 'DeepSeek Chat' });
  write('src-tauri/capabilities/default.json', {
    identifier: 'settings-window',
    windows: ['settings'],
    permissions: [],
  });
  write('src-tauri/tauri.macos.conf.json', {
    bundle: { targets: ['app', 'dmg'], macOS: { minimumSystemVersion: '13.2' } },
  });
  write('src-tauri/src/lib.rs', 'fn setup() {}\n');
  write('scripts/build.test.mjs', '');
  write('.github/workflows/ci.yml', 'run: node --test scripts/build.test.mjs\n');
  write('.github/workflows/quality.yml', 'run: node --test scripts/build.test.mjs\n');
  return { dir, write };
}

test('parses package and lock versions without matching dependencies', () => {
  const cargo = '[package]\nversion = "2.3.4"\n[dependencies]\nversion = "9.9.9"\n';
  assert.equal(parseCargoPackageVersion(cargo), '2.3.4');
  const lock =
    '[[package]]\nname = "decoy"\nversion = "1.0.0"\n\n[[package]]\nname = "app"\nversion = "2.3.4"\n';
  assert.equal(parseCargoLockVersion(lock, 'app'), '2.3.4');
  assert.equal(parseCargoLockVersion(lock, 'missing'), null);
});

test('accepts the locked single-version settings-only zero-permission layout', () => {
  const { dir } = fixture();
  assert.deepEqual(checkRepositoryContracts(dir), []);
});

test('rejects version duplication, drift, and extra capability access', () => {
  const { dir, write } = fixture();
  write('package.json', { name: 'deepseek-chat', version: '1.2.3' });
  write('src-tauri/Cargo.lock', '[[package]]\nname = "deepseek-chat"\nversion = "1.2.4"\n');
  write('src-tauri/capabilities/default.json', {
    identifier: 'settings-window',
    windows: ['settings', 'site'],
    permissions: ['core:webview:allow-set-webview-zoom'],
    remote: { urls: ['*'] },
  });
  const issues = checkRepositoryContracts(dir);
  assert.ok(issues.some((issue) => issue.includes('Cargo.lock')));
  assert.ok(issues.some((issue) => issue.includes('package.json')));
  assert.ok(issues.some((issue) => issue.includes('only the settings window')));
  assert.ok(issues.some((issue) => issue.includes('unexpected capability keys')));
});

test('rejects native zoom hotkeys and unsupported macOS bundle contracts', () => {
  const { dir, write } = fixture();
  write('src-tauri/tauri.conf.json', { app: { zoom_hotkeys_enabled: true } });
  write('src-tauri/src/lib.rs', 'builder.zoom_hotkeys_enabled(true);\n');
  write('src-tauri/tauri.macos.conf.json', {
    bundle: { targets: ['app'], macOS: { minimumSystemVersion: '12.0' } },
  });
  const issues = checkRepositoryContracts(dir);
  assert.ok(issues.some((issue) => issue.includes('tauri.conf.json')));
  assert.ok(issues.some((issue) => issue.includes('src-tauri/src/lib.rs')));
  assert.ok(issues.some((issue) => issue.includes('minimum macOS version')));
  assert.ok(issues.some((issue) => issue.includes('app and dmg')));
});

test('rejects nested or non-JSON capabilities and inline capability grants', () => {
  const { dir, write } = fixture();
  fs.mkdirSync(path.join(dir, 'src-tauri/capabilities/app'));
  write('src-tauri/capabilities/app/default.toml', '[[permission]]\n');
  write('src-tauri/capabilities/nested/extra.json', {
    identifier: 'extra',
    windows: ['site'],
    permissions: ['core:webview:allow-set-webview-zoom'],
  });
  write('src-tauri/tauri.macos.conf.json', {
    app: { security: { capabilities: [{ identifier: 'inline', windows: ['site'] }] } },
    bundle: { targets: ['app', 'dmg'], macOS: { minimumSystemVersion: '13.2' } },
  });
  const issues = checkRepositoryContracts(dir);
  assert.ok(issues.some((issue) => issue.includes('unsupported capability format')));
  assert.ok(issues.some((issue) => issue.includes('only the settings window')));
  assert.ok(issues.some((issue) => issue.includes('inline capabilities are forbidden')));
});

test('rejects both zoom hotkey spellings and calls in nested Rust modules', () => {
  const { dir, write } = fixture();
  write('src-tauri/tauri.windows.conf.json', {
    version: '9.9.9',
    app: { windows: [{ label: 'main', zoomHotkeysEnabled: true }] },
  });
  write('src-tauri/src/ui/mod.rs', 'window.zoom_hotkeys_enabled(true);\n');
  const issues = checkRepositoryContracts(dir);
  assert.ok(issues.some((issue) => issue.includes('tauri.windows.conf.json')));
  assert.ok(
    issues.some((issue) => issue.includes('tauri.windows.conf.json: must not duplicate')),
  );
  assert.ok(issues.some((issue) => issue.includes('src-tauri/src/ui/mod.rs')));
});

test('requires every JavaScript test file to run in both CI workflows', () => {
  const { dir, write } = fixture();
  write('scripts/new-behavior.test.mjs', '');
  write('.github/workflows/ci.yml', 'run: node --test scripts/build.test.mjs scripts/new-behavior.test.mjs\n');
  const issues = checkRepositoryContracts(dir);
  assert.ok(
    issues.some((issue) => issue.includes('quality.yml: does not run scripts/new-behavior.test.mjs')),
  );
  assert.ok(!issues.some((issue) => issue.includes('ci.yml: does not run')));
});
