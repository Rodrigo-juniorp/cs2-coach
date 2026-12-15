# Instala o CS2 Coach para o usuario atual e cria o atalho no menu Iniciar.
#
# O que faz:
#   1. copia o executavel para %LOCALAPPDATA%\Programs\CS2 Coach;
#   2. gera o icon.ico (tools/make-icon.ps1) e aplica no atalho;
#   3. cria "CS2 Coach" no menu Iniciar (tambem aparece na busca do Windows);
#   4. opcionalmente abre o app para conferir.
#
# Os dados NAO ficam nessa pasta: continuam em %APPDATA%\cs2-coach\data.json.
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File install.ps1
#   powershell -ExecutionPolicy Bypass -File install.ps1 -Exe C:\caminho\cs2-coach.exe
#   powershell -ExecutionPolicy Bypass -File install.ps1 -Zip cs2-coach-windows-x64.zip
#   powershell -ExecutionPolicy Bypass -File install.ps1 -Launch
#   powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall

param(
    [string]$Exe,
    [string]$Zip,
    [switch]$Launch,
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$destino = Join-Path $env:LOCALAPPDATA "Programs\CS2 Coach"
$alvo = Join-Path $destino "cs2-coach.exe"
$ico = Join-Path $destino "icon.ico"
$atalho = Join-Path ([Environment]::GetFolderPath("Programs")) "CS2 Coach.lnk"

if ($Uninstall) {
    Get-Process cs2-coach -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 500
    if (Test-Path $atalho) { Remove-Item $atalho -Force; Write-Host "atalho removido do menu Iniciar" }
    if (Test-Path $destino) { Remove-Item $destino -Recurse -Force; Write-Host "programa removido de $destino" }
    Write-Host "Pronto. Os dados em $env:APPDATA\cs2-coach foram mantidos." -ForegroundColor Green
    return
}

# ---------------------------------------------------------------- executavel
if ($Zip) {
    $Zip = (Resolve-Path $Zip).Path
    $tmp = Join-Path $env:TEMP ("cs2-coach-zip-" + [guid]::NewGuid().ToString("N"))
    Expand-Archive -Path $Zip -DestinationPath $tmp -Force
    $achado = Get-ChildItem $tmp -Recurse -Filter "cs2-coach.exe" | Select-Object -First 1
    if (-not $achado) { throw "nao encontrei cs2-coach.exe dentro de $Zip" }
    $Exe = $achado.FullName
}
elseif (-not $Exe) {
    $candidatos = @(
        (Join-Path $root "target\release\cs2-coach.exe"),
        (Join-Path $env:TEMP "cs2-coach-target\release\cs2-coach.exe"),
        (Join-Path $root "target\debug\cs2-coach.exe")
    )
    $Exe = $candidatos | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Exe) {
        throw "nenhum build encontrado. Rode 'build.ps1 -Release' antes, ou passe -Exe/-Zip."
    }
}
if (-not (Test-Path $Exe)) { throw "executavel nao encontrado: $Exe" }

# Uma copia antiga em execucao trava o arquivo.
Get-Process cs2-coach -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

New-Item -ItemType Directory -Force -Path $destino | Out-Null
Copy-Item $Exe $alvo -Force
$tamanho = [math]::Round((Get-Item $alvo).Length / 1MB, 2)
Write-Host "instalado: $alvo ($tamanho MB)" -ForegroundColor Green

# --------------------------------------------------------------------- icone
& (Join-Path $root "tools\make-icon.ps1") -OutFile $ico | Out-Null

# -------------------------------------------------------------------- atalho
$sh = New-Object -ComObject WScript.Shell
$lnk = $sh.CreateShortcut($atalho)
$lnk.TargetPath = $alvo
$lnk.WorkingDirectory = $destino
$lnk.Description = "CS2 Coach - treino e desempenho no Counter-Strike 2"
$lnk.IconLocation = "$ico,0"
$lnk.Save()
Write-Host "atalho: $atalho" -ForegroundColor Green

# O Explorer guarda o icone em cache; avisa para redesenhar.
Start-Process -FilePath "ie4uinit.exe" -ArgumentList "-show" -WindowStyle Hidden -ErrorAction SilentlyContinue

if ($Launch) {
    Start-Process -FilePath $atalho
    Write-Host "abrindo o app..."
} else {
    Write-Host ""
    Write-Host "Procure por 'CS2 Coach' no menu Iniciar ou na busca do Windows." -ForegroundColor Cyan
}
