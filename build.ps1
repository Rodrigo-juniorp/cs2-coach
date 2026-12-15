# Compila o CS2 Coach no Windows.
#
# Existe por dois motivos praticos:
#
# 1. Se o caminho do projeto tem espaco ou acento (ex.: "Documentos\Projeto
#    Padrao\cs2-coach"), o linker do toolchain GNU falha. Nesse caso o build vai
#    para uma pasta ASCII em %TEMP% (o codigo-fonte continua onde esta).
# 2. Se o WinLibs estiver instalado pelo winget, o dlltool dele entra no PATH
#    automaticamente — o toolchain GNU do Windows precisa desse binario.
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File build.ps1
#   powershell -ExecutionPolicy Bypass -File build.ps1 -Release
#   powershell -ExecutionPolicy Bypass -File build.ps1 -Test

param(
    [switch]$Release,
    [switch]$Test
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

# cargo/rustup (o instalador do rustup coloca aqui; sessoes abertas antes da
# instalacao nao enxergam).
if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path (Join-Path $cargoBin "cargo.exe")) {
        $env:PATH = "$cargoBin;$env:PATH"
    } else {
        throw "cargo nao encontrado. Instale o Rust: https://rustup.rs"
    }
}

# dlltool do WinLibs instalado por winget (toolchain GNU).
if (-not (Get-Command dlltool.exe -ErrorAction SilentlyContinue)) {
    $dlltool = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" `
        -Recurse -Filter "dlltool.exe" -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($dlltool) {
        $env:PATH = "$($dlltool.DirectoryName);$env:PATH"
        Write-Host "dlltool encontrado em $($dlltool.DirectoryName)" -ForegroundColor DarkGray
    }
}

# Caminho com acento ou espaco atrapalha o linker; manda o target para %TEMP%.
if ($root -match '[^\x00-\x7F]| ') {
    $env:CARGO_TARGET_DIR = Join-Path $env:TEMP "cs2-coach-target"
    Write-Host "caminho com acento/espaco: target em $env:CARGO_TARGET_DIR" -ForegroundColor DarkGray
}

if ($Test) {
    cargo test --all-targets
} elseif ($Release) {
    cargo build --release
    $exe = if ($env:CARGO_TARGET_DIR) {
        Join-Path $env:CARGO_TARGET_DIR "release\cs2-coach.exe"
    } else {
        Join-Path $root "target\release\cs2-coach.exe"
    }
    Write-Host "exe: $exe" -ForegroundColor Green
} else {
    cargo build
}
