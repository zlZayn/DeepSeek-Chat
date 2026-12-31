import assert from 'node:assert/strict';
import test from 'node:test';

import {
  isInstallerArtifact,
  isInstallerForVersion,
  parseBundleArgs,
  selectInstaller,
} from './build.mjs';

test('parses supported target forms', () => {
  assert.deepEqual(parseBundleArgs([]), { help: false, target: null });
  assert.deepEqual(parseBundleArgs(['--target', 'universal-apple-darwin']), {
    help: false,
    target: 'universal-apple-darwin',
  });
  assert.deepEqual(parseBundleArgs(['--target=aarch64-apple-darwin']), {
    help: false,
    target: 'aarch64-apple-darwin',
  });
});

test('accepts bundle help without starting a build', () => {
  assert.deepEqual(parseBundleArgs(['--help']), { help: true, target: null });
  assert.deepEqual(parseBundleArgs(['-h']), { help: true, target: null });
  assert.throws(() => parseBundleArgs(['--help', '--target', 'x']), /cannot be combined/);
});

test('rejects unknown, incomplete, duplicate, and unsafe target options', () => {
  assert.throws(() => parseBundleArgs(['--targt', 'universal-apple-darwin']), /Unknown bundle option/);
  assert.throws(() => parseBundleArgs(['--target']), /Missing value/);
  assert.throws(() => parseBundleArgs(['--target', '--verbose']), /Missing value/);
  assert.throws(() => parseBundleArgs(['--target', 'x', '--target', 'y']), /Duplicate/);
  assert.throws(() => parseBundleArgs(['--target', '../outside']), /Invalid --target/);
  assert.throws(() => parseBundleArgs(['--target', 'x;calc']), /Invalid --target/);
  assert.throws(() => parseBundleArgs(['--target', '..']), /Invalid --target/);
  assert.throws(() => parseBundleArgs(['--target=.']), /Invalid --target/);
  assert.throws(() => parseBundleArgs(['--target', '.hidden']), /Invalid --target/);
});

test('matches versioned installers on each platform', () => {
  const version = '1.6.3';
  assert.equal(isInstallerForVersion('win32', 'DeepSeek Chat_1.6.3_x64-setup.exe', version), true);
  assert.equal(isInstallerForVersion('win32', 'DeepSeek Chat_1.6.30_x64-setup.exe', version), false);
  assert.equal(isInstallerForVersion('darwin', 'DeepSeek Chat_1.6.3_universal.dmg', version), true);
  assert.equal(isInstallerForVersion('darwin', 'DeepSeek Chat_1.6.30_universal.dmg', version), false);
  assert.equal(isInstallerForVersion('linux', 'deepseek-chat_1.6.3_amd64.AppImage', version), true);
  assert.equal(isInstallerForVersion('linux', 'deepseek-chat_1.6.30_amd64.AppImage', version), false);
  assert.equal(isInstallerForVersion('freebsd', 'DeepSeek Chat_1.6.3_x64-setup.exe', version), false);
});

test('recognizes all supported installer artifacts', () => {
  for (const name of ['setup.exe', 'app.dmg', 'app.AppImage', 'APP.APPIMAGE']) {
    assert.equal(isInstallerArtifact(name), true, name);
  }
  for (const name of ['app.msi', 'app.zip', 'app.exe.tmp', 'notes.txt']) {
    assert.equal(isInstallerArtifact(name), false, name);
  }
});

test('selects the newest current installer built after the start time', () => {
  const files = [
    { name: 'DeepSeek Chat_1.6.3_x64-setup.exe', mtimeMs: 1_000 },
    { name: 'DeepSeek Chat_1.6.30_x64-setup.exe', mtimeMs: 20_000 },
    { name: 'DeepSeek Chat_1.6.3_arm64-setup.exe', mtimeMs: 9_500 },
    { name: 'DeepSeek Chat_1.6.3_x64-setup.exe', mtimeMs: 9_000 },
    { name: 'DeepSeek Chat_1.6.3_x64-setup.exe.blockmap', mtimeMs: 9_800 },
  ];
  const selected = selectInstaller({
    platform: 'win32',
    version: '1.6.3',
    files,
    startedAtMs: 10_000,
  });
  assert.equal(selected?.name, 'DeepSeek Chat_1.6.3_arm64-setup.exe');
  assert.equal(
    selectInstaller({
      platform: 'win32',
      version: '1.6.3',
      files: [{ name: 'DeepSeek Chat_1.6.3_x64-setup.exe', mtimeMs: 1_000 }],
      startedAtMs: 10_000,
    }),
    null,
  );
});
