param(
  [ValidateSet('check', 'test', 'dev', 'exe', 'bundle')]
  [string]$Task = 'check'
)
$ErrorActionPreference = 'Continue'
$root = Split-Path $PSScriptRoot -Parent
$tauri = Join-Path $root 'node_modules\.bin\tauri.cmd'
$manifest = Join-Path $root 'src-tauri\Cargo.toml'

switch ($Task) {
  'check'  { cargo check --manifest-path $manifest }
  'test'   { cargo test --lib --manifest-path $manifest }
  'dev'    { & $tauri dev }
  'exe'    { & $tauri build --no-bundle }
  'bundle' {
    # Tauri CLI 2.13 has no --profile; override release for distribution only.
    $env:CARGO_PROFILE_RELEASE_LTO = 'fat'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
    $env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
    $env:CARGO_PROFILE_RELEASE_PANIC = 'abort'
    try { & $tauri build --bundles nsis }
    finally {
      Remove-Item Env:CARGO_PROFILE_RELEASE_LTO, Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS,
        Env:CARGO_PROFILE_RELEASE_STRIP, Env:CARGO_PROFILE_RELEASE_PANIC -ErrorAction SilentlyContinue
    }
  }
}
if ($LASTEXITCODE -ne 0) {
  $ErrorActionPreference = 'Stop'
  throw "$Task failed (exit $LASTEXITCODE)"
}
