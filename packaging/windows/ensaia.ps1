# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: what the pictures of fotografa.ps1 do not show, on the installed copy (its Start menu
# shortcut carries the AppUserModelID):
#   1. the language of the system: with the regional format in Portuguese and no LANGUAGE, the window is in
#      Portuguese (and in Spanish with Spanish);
#   2. a notification: the program's own PowerShell script (read from main.rs, as it is built in), with its title
#      and text in environment variables, shows the toast; the screen is taken while it is up;
#   3. the activity log, in %LOCALAPPDATA%\logbeamlink (the local time of its lines is a test of src/hora.rs,
#      run by the workflow with the time zone of Paris).
# Usage: ensaia.ps1 -Programa <installed logbeamlink.exe> -Codigo src\bin\logbeamlink\main.rs -Saida fotos-ensaios
param(
    [Parameter(Mandatory = $true)][string]$Programa,
    [Parameter(Mandatory = $true)][string]$Codigo,
    [Parameter(Mandatory = $true)][string]$Saida
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Saida | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
$ecra = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
function Foto-Ecra([string]$Ficheiro) {
    $bmp = New-Object System.Drawing.Bitmap $ecra.Width, $ecra.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($ecra.Left, $ecra.Top, 0, 0, $bmp.Size)
    $g.Dispose()
    $bmp.Save($Ficheiro, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Host "foto: $Ficheiro"
}
$falhas = 0

# 1. Language of the system
foreach ($v in @('LANGUAGE', 'LC_ALL', 'LC_MESSAGES', 'LANG')) { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
$cultura = (Get-Culture).Name
foreach ($c in @('pt-PT', 'es-ES')) {
    Set-Culture $c
    $p = Start-Process -FilePath $Programa -ArgumentList '--demonstracao' -PassThru
    $h = [IntPtr]::Zero
    for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
        Start-Sleep -Milliseconds 500
        $p.Refresh()
        if ($p.HasExited) { break }
        $h = $p.MainWindowHandle
    }
    if ($h -eq [IntPtr]::Zero) { Write-Host "SEM JANELA: língua do sistema $c"; $falhas++; if (-not $p.HasExited) { $p.Kill() }; continue }
    Start-Sleep -Seconds 4
    Foto-Ecra (Join-Path $Saida "sistema-$c.png")
    [void]$p.CloseMainWindow()
    Start-Sleep -Milliseconds 1500
    if (-not $p.HasExited) { $p.Kill() }
}
Set-Culture $cultura
Write-Host "formato regional reposto: $((Get-Culture).Name)"

# 2. Notification: the script exactly as main.rs builds it in (a "\" at the end of a line, in Rust, joins it to the
# next one without the spaces)
$fonte = Get-Content -Raw -Encoding utf8 $Codigo
$m = [regex]::Match($fonte, 'const SCRIPT: &str = "(.*?)";', 'Singleline')
if (-not $m.Success) { throw "SCRIPT não encontrado em $Codigo" }
$script = [regex]::Replace($m.Groups[1].Value, '\\\r?\n\s*', '')
$env:LOGBEAMLINK_TITULO = 'Alarmes'
$env:LOGBEAMLINK_CORPO = "CT1DEMO-R entrou no directório`nensaio com 'aspas' e `$(Get-Date) que não pode correr"
$env:LOGBEAMLINK_AUMID = 'org.logbeam.LogBeamLink'
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command $script
$codigoNotif = $LASTEXITCODE
Write-Host "notificação: código $codigoNotif"
if ($codigoNotif -ne 0) { $falhas++ }
Start-Sleep -Seconds 2
Foto-Ecra (Join-Path $Saida 'notificacao.png')
Remove-Item Env:LOGBEAMLINK_TITULO, Env:LOGBEAMLINK_CORPO, Env:LOGBEAMLINK_AUMID

# 3. Activity log
$registo = Join-Path $env:LOCALAPPDATA 'logbeamlink\activity.log'
if (Test-Path $registo) {
    Write-Host "registo: $registo ($((Get-Item $registo).Length) bytes)"
} else { Write-Host "SEM REGISTO: $registo"; $falhas++ }

Write-Host "falhas: $falhas"
if ($falhas -gt 0) { exit 1 }
