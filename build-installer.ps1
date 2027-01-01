$ErrorActionPreference = 'Stop'

cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "Rust build failed with exit code $LASTEXITCODE."
}

$compiler = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if (-not $compiler) {
    $candidates = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $compilerPath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $compilerPath) {
        throw "Install Inno Setup 6 or add ISCC.exe to PATH, then run this script again."
    }
} else {
    $compilerPath = $compiler.Source
}

& $compilerPath (Join-Path $PSScriptRoot 'installer\windows-ui-taskbar.iss')
if ($LASTEXITCODE -ne 0) {
    throw "Inno Setup failed with exit code $LASTEXITCODE."
}

Write-Host "Installer created in the dist folder."
