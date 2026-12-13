$ErrorActionPreference="Stop"
$PSNativeCommandUseErrorActionPreference=$true
$env:KITTYCAR_BUILD_ID="kittycar-1.4.1-local"
$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot "target"
$dest=Split-Path $PSScriptRoot
Push-Location $PSScriptRoot
try {
    $common="--remap-path-prefix=$env:USERPROFILE=/builder -C link-arg=/PDBALTPATH:%_PDB%"
    $env:CFLAGS="/experimental:deterministic /pathmap:$env:USERPROFILE=C:\builder"
    $env:RUSTFLAGS="$common -C target-cpu=x86-64-v3"
    cargo build --release --locked -p larp --target x86_64-pc-windows-msvc
    $env:RUSTFLAGS=$common
    Set-Location launcher
    pnpm install --frozen-lockfile
    pnpm run build
    Set-Location src-tauri
    cargo build --release --locked
    Copy-Item "$env:CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release/kittycar.exe" $dest -Force
    Copy-Item "$env:CARGO_TARGET_DIR/release/larp-launcher.exe" "$dest/KIttycar-Launcher.exe" -Force
} finally { Pop-Location }

