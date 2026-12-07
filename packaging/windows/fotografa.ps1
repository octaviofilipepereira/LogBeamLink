# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: pictures of the window in demonstration mode (example stations, no sound, no network), in
# the 4 languages, to see the build working. The whole screen is taken, so the settings and the About window (on
# top of the main one) come in too. One more picture opens the settings with a click on the button, as a person
# does, to see where Windows puts that window.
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
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class LblJanela {
    public delegate bool Visita(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] public static extern bool EnumWindows(Visita v, IntPtr p);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int modo);
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Esq, Cima, Dir, Baixo; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
    public static string Titulo(IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
    // The visible top-level windows of a process, with a title
    public static IntPtr[] DoProcesso(int pid) {
        var lista = new List<IntPtr>();
        EnumWindows((h, p) => {
            uint dono; GetWindowThreadProcessId(h, out dono);
            if (dono == (uint)pid && IsWindowVisible(h) && Titulo(h).Length > 0) lista.Add(h);
            return true;
        }, IntPtr.Zero);
        return lista.ToArray();
    }
    public static void Clica(int x, int y) {
        SetCursorPos(x, y);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }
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

# Starts the program and waits for its windows; the main one ("LogBeamLink") is maximized, the others (settings,
# About) come to the front. Gives the process and the main window, or $null.
function Abre([string]$Arg) {
    $p = Start-Process -FilePath $Programa -ArgumentList $Arg -PassThru
    $janelas = @()
    for ($i = 0; $i -lt 60 -and $janelas.Count -eq 0; $i++) {
        Start-Sleep -Milliseconds 500
        if ($p.HasExited) { break }
        $janelas = @([LblJanela]::DoProcesso($p.Id))
    }
    if ($janelas.Count -eq 0) {
        $codigo = if ($p.HasExited) { $p.ExitCode } else { 'ainda a correr' }
        Write-Host "SEM JANELA: $Arg (código: $codigo)"
        if (-not $p.HasExited) { $p.Kill() }
        return $null
    }
    Start-Sleep -Milliseconds 1500
    $janelas = @([LblJanela]::DoProcesso($p.Id))
    $principal = $janelas | Where-Object { [LblJanela]::Titulo($_) -eq 'LogBeamLink' } | Select-Object -First 1
    if (-not $principal) { $principal = $janelas[0] }
    [void][LblJanela]::ShowWindow($principal, 3)
    [void][LblJanela]::SetForegroundWindow($principal)
    foreach ($h in $janelas) { if ($h -ne $principal) { [void][LblJanela]::SetForegroundWindow($h) } }
    Start-Sleep -Seconds 3
    return @{ Processo = $p; Principal = $principal }
}

function Fecha($a) {
    [void]$a.Processo.CloseMainWindow()
    Start-Sleep -Milliseconds 1500
    if (-not $a.Processo.HasExited) { $a.Processo.Kill(); Start-Sleep -Milliseconds 500 }
}

$falhas = 0
foreach ($lingua in @('pt', 'en', 'es', 'fr')) {
    $env:LANGUAGE = $lingua
    # cq: the window of Call CQ; cq-a-chamar: the call going on (the demonstration's answer comes after 8 s)
    foreach ($modo in @('', 'ligado', 'definicoes', 'acerca', 'mapa', 'paises', 'cq', 'cq-a-chamar')) {
        $nome = if ($modo) { $modo } else { 'lista' }
        $arg = if ($modo) { "--demonstracao=$modo" } else { '--demonstracao' }
        $a = Abre $arg
        if (-not $a) { $falhas++; continue }
        $f = Join-Path $Saida "windows-$lingua-$nome.png"
        Foto-Ecra $f
        Write-Host "foto: $f (janelas: $(([LblJanela]::DoProcesso($a.Processo.Id) | ForEach-Object { [LblJanela]::Titulo($_) }) -join ' | '); memória: $([math]::Round($a.Processo.WorkingSet64 / 1MB)) MB)"
        Fecha $a
    }
}

# The settings opened with a click on the gear button (second button from the right of the title bar, left of
# About), as a person does: where does Windows put the window?
$env:LANGUAGE = 'pt'
$a = Abre '--demonstracao'
if ($a) {
    $r = New-Object LblJanela+Rect
    [void][LblJanela]::GetWindowRect($a.Principal, [ref]$r)
    Foto-Ecra (Join-Path $Saida 'windows-pt-antes-do-clique.png')
    [LblJanela]::Clica($r.Dir - 206, $r.Cima + 22)
    Start-Sleep -Seconds 3
    $f = Join-Path $Saida 'windows-pt-definicoes-clique.png'
    Foto-Ecra $f
    Write-Host "foto: $f (janelas: $(([LblJanela]::DoProcesso($a.Processo.Id) | ForEach-Object { [LblJanela]::Titulo($_) }) -join ' | '))"
    Fecha $a
} else { $falhas++ }

Remove-Item Env:LANGUAGE -ErrorAction SilentlyContinue
Write-Host "falhas: $falhas"
if ($falhas -gt 0) { exit 1 }
