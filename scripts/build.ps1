param(
  [ValidateSet('check', 'test', 'dev', 'exe', 'bundle')]
  [string]$Task = 'check'
)
$ErrorActionPreference = 'Continue'
$root = Split-Path $PSScriptRoot -Parent
$tauri = Join-Path $root 'node_modules\.bin\tauri.cmd'
$manifest = Join-Path $root 'src-tauri\Cargo.toml'
$profileVars = @(
  'CARGO_PROFILE_RELEASE_LTO',
  'CARGO_PROFILE_RELEASE_CODEGEN_UNITS',
  'CARGO_PROFILE_RELEASE_STRIP',
  'CARGO_PROFILE_RELEASE_PANIC'
)

function Assert-Cargo {
  if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'cargo not found on PATH'
  }
}

function Assert-Tauri {
  if (-not (Test-Path -LiteralPath $tauri)) {
    throw "Tauri CLI not found at $tauri (run npm install first)"
  }
}

function Copy-BundleToDist {
  param([datetime]$BuildStarted)

  Assert-Cargo
  $global:LASTEXITCODE = 1
  $metadataJson = & cargo metadata --no-deps --format-version 1 --manifest-path $manifest
  if ($global:LASTEXITCODE -ne 0) {
    throw "cargo metadata failed (exit $global:LASTEXITCODE)"
  }
  $metadata = ($metadataJson -join "`n") | ConvertFrom-Json
  $targetDir = $metadata.target_directory
  $version = $metadata.packages[0].version

  $bundleDir = Join-Path $targetDir 'release\bundle\nsis'
  $pattern = "*_${version}_*-setup.exe"
  $installer = Get-ChildItem -LiteralPath $bundleDir -Filter $pattern -File -ErrorAction SilentlyContinue |
    Where-Object { $_.LastWriteTime -ge $BuildStarted } |
    Sort-Object -Property LastWriteTime -Descending |
    Select-Object -First 1
  if ($null -eq $installer) {
    throw "Installer for version $version not found under $bundleDir (built after $BuildStarted)"
  }

  $distDir = Join-Path $root 'dist'
  New-Item -ItemType Directory -Path $distDir -Force -ErrorAction Stop | Out-Null
  $destination = Join-Path $distDir $installer.Name
  Copy-Item -LiteralPath $installer.FullName -Destination $destination -Force -ErrorAction Stop

  $sha256 = (Get-FileHash -LiteralPath $destination -Algorithm SHA256 -ErrorAction Stop).Hash
  Write-Host ''
  Write-Host "Installer: $($installer.FullName)"
  Write-Host "Archived:  $destination"
  Write-Host "SHA256:    $sha256"

  $others = Get-ChildItem -LiteralPath $distDir -Filter '*-setup.exe' -File -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -ne $installer.Name }
  if ($others) {
    Write-Host 'Other installers already in dist (left untouched):'
    $others | Sort-Object Name | ForEach-Object { Write-Host "  $($_.Name)" }
  }
}

Push-Location -LiteralPath $root
try {
  switch ($Task) {
    'check' {
      Assert-Cargo
      $global:LASTEXITCODE = 1
      cargo check --manifest-path $manifest
    }
    'test' {
      Assert-Cargo
      $global:LASTEXITCODE = 1
      cargo test --lib --manifest-path $manifest
    }
    'dev' {
      Assert-Tauri
      $global:LASTEXITCODE = 1
      & $tauri dev
    }
    'exe' {
      Assert-Tauri
      $global:LASTEXITCODE = 1
      & $tauri build --no-bundle
    }
    'bundle' {
      Assert-Tauri
      $savedProfileVars = @{}
      foreach ($name in $profileVars) {
        $value = [Environment]::GetEnvironmentVariable($name, 'Process')
        if ($null -ne $value) { $savedProfileVars[$name] = $value }
      }
      $buildStarted = Get-Date
      # Tauri CLI 2.13 has no --profile; override release for distribution only.
      $env:CARGO_PROFILE_RELEASE_LTO = 'fat'
      $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
      $env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
      $env:CARGO_PROFILE_RELEASE_PANIC = 'abort'
      try {
        $global:LASTEXITCODE = 1
        & $tauri build --bundles nsis
      }
      finally {
        foreach ($name in $profileVars) {
          if ($savedProfileVars.ContainsKey($name)) {
            [Environment]::SetEnvironmentVariable($name, $savedProfileVars[$name], 'Process')
          } else {
            [Environment]::SetEnvironmentVariable($name, $null, 'Process')
          }
        }
      }
    }
  }
  if ($global:LASTEXITCODE -ne 0) {
    throw "$Task failed (exit $global:LASTEXITCODE)"
  }
  if ($Task -eq 'bundle') {
    Copy-BundleToDist -BuildStarted $buildStarted
  }
}
finally {
  Pop-Location
}
