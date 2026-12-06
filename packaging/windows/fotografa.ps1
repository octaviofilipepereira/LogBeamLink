# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: pictures of the window in demonstration mode (example stations, no sound, no network), in
# the 4 languages, to see the build working. The whole screen is taken, so the settings and the About window (on
# top of the main one) come in too.
# Usage: fotografa.ps1 -Programa dist\LogBeamLink\bin\logbeamlink.exe -Saida fotos
param(
    [Parameter(Mandatory = $true)][string]$Programa,
    [Parameter(Mandatory = $true)][string]$Saida
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Saida | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class LblJanela {
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int modo);
}
"@

# A larger screen when the machine allows it (the default of the build machines is small)
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force -ErrorAction Stop; Start-Sleep -Seconds 2 } catch { Write-Host "resolução: $($_.Exception.Message)" }
$ecra = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Write-Host "ecrã: $($ecra.Width) x $($ecra.Height)"

function Foto-Ecra([string]$Ficheiro) {
    $bmp = New-Object System.Drawing.Bitmap $ecra.Width, $ecra.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($ecra.Left, $ecra.Top, 0, 0, $bmp.Size)
    $g.Dispose()
    $bmp.Save($Ficheiro, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

$falhas = 0
foreach ($lingua in @('pt', 'en', 'es', 'fr')) {
    foreach ($modo in @('', 'ligado', 'definicoes', 'acerca', 'mapa')) {
        $nome = if ($modo) { $modo } else { 'lista' }
        $env:LANGUAGE = $lingua
        $arg = if ($modo) { "--demonstracao=$modo" } else { '--demonstracao' }
        $p = Start-Process -FilePath $Programa -ArgumentList $arg -PassThru
        $h = [IntPtr]::Zero
        for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
            Start-Sleep -Milliseconds 500
            $p.Refresh()
            if ($p.HasExited) { break }
            $h = $p.MainWindowHandle
        }
        if ($h -eq [IntPtr]::Zero) {
            $codigo = if ($p.HasExited) { $p.ExitCode } else { 'ainda a correr' }
            Write-Host "SEM JANELA: $lingua $nome (código: $codigo)"
            if (-not $p.HasExited) { $p.Kill() }
            $falhas++
            continue
        }
        [void][LblJanela]::ShowWindow($h, 3)
        [void][LblJanela]::SetForegroundWindow($h)
        Start-Sleep -Seconds 4
        $f = Join-Path $Saida "windows-$lingua-$nome.png"
        Foto-Ecra $f
        Write-Host "foto: $f (memória do programa: $([math]::Round($p.WorkingSet64 / 1MB)) MB)"
        [void]$p.CloseMainWindow()
        Start-Sleep -Milliseconds 1500
        if (-not $p.HasExited) { $p.Kill(); Start-Sleep -Milliseconds 500 }
    }
}
Remove-Item Env:LANGUAGE -ErrorAction SilentlyContinue
Write-Host "falhas: $falhas"
if ($falhas -gt 0) { exit 1 }
