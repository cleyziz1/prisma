# Compila o Prisma e deixa o prisma.exe nesta pasta.
# Usa uma pasta temporaria curta porque caminhos longos quebram a compilacao.
$cargo = "$env:USERPROFILE\.cargo\bin"
$env:PATH = "$cargo;$env:PATH"
# O padrao do PC pode ser o msvc, que pede o Visual Studio.
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
$env:PRISMA_RUST = & "$cargo\rustc.exe" --print sysroot
$env:CARGO_TARGET_DIR = "$env:TEMP\prisma-build"
New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR | Out-Null
$dll = "$env:CARGO_TARGET_DIR\dlltool-lld.exe"
if (-not (Test-Path $dll)) {
    cmd /c "rustc -O ""$PSScriptRoot\ferramentas\dlltool.rs"" -o ""$dll"" 2>&1"
    if ($LASTEXITCODE -ne 0) { exit 1 }
}
$env:PRISMA_PONTES = "$env:CARGO_TARGET_DIR\pontes"
if (-not (Test-Path "$env:PRISMA_PONTES\ld.exe")) {
    New-Item -ItemType Directory -Force $env:PRISMA_PONTES | Out-Null
    cmd /c "rustc -O ""$PSScriptRoot\ferramentas\ld.rs"" -o ""$env:PRISMA_PONTES\ld.exe"" 2>&1"
    if ($LASTEXITCODE -ne 0) { exit 1 }
}
# Sem isto, o caminho da sua pasta de usuario fica gravado dentro do programa.
$env:CARGO_ENCODED_RUSTFLAGS = "-Cdlltool=$dll$([char]31)--remap-path-prefix=$env:USERPROFILE=~"
cmd /c "cargo build --release --manifest-path ""$PSScriptRoot\Cargo.toml"" 2>&1"
if ($LASTEXITCODE -ne 0) { exit 1 }
Copy-Item "$env:CARGO_TARGET_DIR\release\prisma.exe" "$PSScriptRoot\prisma.exe" -Force -ErrorAction Stop
if (-not $?) { "Feche o Prisma e tente de novo."; exit 1 }
"Pronto: $PSScriptRoot\prisma.exe"

