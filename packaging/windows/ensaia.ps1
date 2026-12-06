# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: what the pictures of fotografa.ps1 do not show, on the installed copy (its Start menu
# shortcut carries the AppUserModelID):
#   1. the language of the system: with the regional format in Portuguese and no LANGUAGE, the window is in
#      Portuguese (and in Spanish with Spanish);
#   2. «Guardar» in the settings of the demonstration: its own file (in the temporary folder) is written, the real
#      settings are not, and the program starts again (a new process);
#   3. a notification: the program's own PowerShell script (read from main.rs, as it is built in), with its title
#      and text in environment variables, shows the toast; the screen is taken while it is up;
#   4. the activity log, in %LOCALAPPDATA%\logbeamlink (the local time of its lines is a test of src/hora.rs,
#      run by the workflow with the time zone of Paris), with the line of letra.rs: the flags font loaded from the
#      program folder and put after the system's font, one point bigger;
#   5. the star and the bell of the station list: a double click leaves them as they were, a single click turns
#      them over;
#   6. a click on a column title sorts the list by it (twice: the other way round).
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

# 2. Save the settings and start again: Windows has no exec, so a new process starts (main.rs, recomeca) and the
# settings file is written without Unix permissions (config.rs). The demonstration's settings window is used (it
# writes its own file, demo.rs, never the real one: the real one must still be missing at the end): a
# password ("x", only on this build machine) is typed and «Guardar» is clicked. The button is found by its blue
# (suggested-action) at the bottom of the window; the password field is 200 px left and 525 px above it.
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class LblEnsaio {
    public delegate bool Visita(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] public static extern bool EnumWindows(Visita v, IntPtr p);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Esq, Cima, Dir, Baixo; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
    public static string Titulo(IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
    public static IntPtr Janela(int pid, string titulo) {
        IntPtr achada = IntPtr.Zero;
        EnumWindows((h, p) => {
            uint dono; GetWindowThreadProcessId(h, out dono);
            if (dono == (uint)pid && IsWindowVisible(h) && Titulo(h) == titulo) { achada = h; return false; }
            return true;
        }, IntPtr.Zero);
        return achada;
    }
    public static void Clica(int x, int y) {
        SetCursorPos(x, y);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }
}
"@
$env:LANGUAGE = 'pt'
$definicoes = Join-Path $env:APPDATA 'logbeamlink\config.toml'
$doDemo = Join-Path ([System.IO.Path]::GetTempPath()) 'logbeamlink-demonstracao.toml'
Remove-Item $definicoes, $doDemo -ErrorAction SilentlyContinue
# (the demonstration's "definicoes" mode only opens the window for the pictures, with nothing to do after saving;
# the settings are opened here with the gear button, as a person does)
$p = Start-Process -FilePath $Programa -ArgumentList '--demonstracao' -PassThru
$principal = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $principal -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    if ($p.HasExited) { break }
    $principal = [LblEnsaio]::Janela($p.Id, 'LogBeamLink')
}
$dlg = [IntPtr]::Zero
if ($principal -ne [IntPtr]::Zero) {
    Start-Sleep -Seconds 2
    [void][LblEnsaio]::SetForegroundWindow($principal)
    Start-Sleep -Milliseconds 500
    $rp = New-Object LblEnsaio+Rect
    [void][LblEnsaio]::GetWindowRect($principal, [ref]$rp)
    [LblEnsaio]::Clica($rp.Dir - 206, $rp.Cima + 22)
    for ($i = 0; $i -lt 20 -and $dlg -eq [IntPtr]::Zero; $i++) {
        Start-Sleep -Milliseconds 500
        $dlg = [LblEnsaio]::Janela($p.Id, 'Definições')
    }
}
if ($dlg -eq [IntPtr]::Zero) {
    Write-Host "SEM JANELA: Definições"; $falhas++
    if (-not $p.HasExited) { $p.Kill() }
} else {
    Start-Sleep -Seconds 2
    [void][LblEnsaio]::SetForegroundWindow($dlg)
    Start-Sleep -Milliseconds 500
    $r = New-Object LblEnsaio+Rect
    [void][LblEnsaio]::GetWindowRect($dlg, [ref]$r)
    # the blue of «Guardar», in the bottom 140 px of the window
    $y0 = [math]::Max($r.Baixo - 140, $r.Cima)
    $larg = $r.Dir - $r.Esq; $alt = $r.Baixo - $y0
    $bmp = New-Object System.Drawing.Bitmap $larg, $alt
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.Esq, $y0, 0, 0, $bmp.Size)
    $g.Dispose()
    $xs = @(); $ys = @()
    for ($y = 0; $y -lt $alt; $y += 2) {
        for ($x = 0; $x -lt $larg; $x += 2) {
            $c = $bmp.GetPixel($x, $y)
            if ([math]::Abs($c.R - 53) -lt 30 -and [math]::Abs($c.G - 132) -lt 30 -and [math]::Abs($c.B - 228) -lt 30) { $xs += $x; $ys += $y }
        }
    }
    $bmp.Dispose()
    if ($xs.Count -lt 20) {
        Write-Host "SEM BOTÃO Guardar (pontos azuis: $($xs.Count))"; $falhas++
        $p.Kill()
    } else {
        $gx = $r.Esq + [int](($xs | Measure-Object -Minimum -Maximum | ForEach-Object { ($_.Minimum + $_.Maximum) / 2 }))
        $gy = $y0 + [int](($ys | Measure-Object -Minimum -Maximum | ForEach-Object { ($_.Minimum + $_.Maximum) / 2 }))
        Write-Host "Guardar em $gx,$gy (janela $($r.Esq),$($r.Cima)-$($r.Dir),$($r.Baixo))"
        [LblEnsaio]::Clica($gx - 200, $gy - 525)
        Start-Sleep -Milliseconds 700
        [System.Windows.Forms.SendKeys]::SendWait('x')
        Start-Sleep -Milliseconds 700
        Foto-Ecra (Join-Path $Saida 'recomeco-antes.png')
        $antes = Get-Date
        [LblEnsaio]::Clica($gx, $gy)
        $novo = $null
        for ($i = 0; $i -lt 40 -and -not $novo; $i++) {
            Start-Sleep -Milliseconds 500
            $novo = Get-Process logbeamlink -ErrorAction SilentlyContinue |
                Where-Object { $_.Id -ne $p.Id -and $_.StartTime -ge $antes.AddSeconds(-1) -and $_.MainWindowHandle -ne [IntPtr]::Zero } |
                Select-Object -First 1
        }
        Start-Sleep -Seconds 3
        $p.Refresh()
        Write-Host "recomeço: processo antigo terminou: $($p.HasExited); novo: $(if ($novo) { "$($novo.Id), janela «$($novo.MainWindowTitle)»" } else { 'nenhum' })"
        Write-Host "definições da demonstração gravadas: $(Test-Path $doDemo)$(if (Test-Path $doDemo) { '; ' + ((Get-Content $doDemo | Select-String '^callsign') -join ' ') })"
        Write-Host "definições verdadeiras intactas (sem ficheiro): $(-not (Test-Path $definicoes))"
        Foto-Ecra (Join-Path $Saida 'recomeco-depois.png')
        if (-not $p.HasExited -or -not $novo -or -not (Test-Path $doDemo) -or (Test-Path $definicoes)) { $falhas++ }
        Get-Process logbeamlink -ErrorAction SilentlyContinue | Stop-Process -Force
        if (-not $p.HasExited) { $p.Kill() }
    }
}
Remove-Item $definicoes, $doDemo -ErrorAction SilentlyContinue
Remove-Item Env:LANGUAGE -ErrorAction SilentlyContinue

# 3. Notification: the script exactly as main.rs builds it in (a "\" at the end of a line, in Rust, joins it to the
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

# 4. Activity log
$registo = Join-Path $env:LOCALAPPDATA 'logbeamlink\activity.log'
if (Test-Path $registo) {
    Write-Host "registo: $registo ($((Get-Item $registo).Length) bytes)"
    $linhas = Get-Content -LiteralPath $registo -Encoding UTF8
    $linhas | Where-Object { $_ -match 'letters: |flags font' } | ForEach-Object { Write-Host "  $_" }
    if ($linhas -match 'flags font not loaded') { Write-Host 'TIPO DE LETRA DAS BANDEIRAS NÃO CARREGADO'; $falhas++ }
    elseif (-not ($linhas -match 'letters: .* -> .*,LogBeamLink Flags \d+')) { Write-Host 'SEM A LINHA DA LETRA'; $falhas++ }
} else { Write-Host "SEM REGISTO: $registo"; $falhas++ }

# 5. The star and the bell of the station list: a double click connects and leaves them as they were; a single
# click turns them over, after the double-click time (main.rs, clique_simples). The lit ones are in the theme's blue:
# the star column is the leftmost column of small blue things in the list, the bell column 34 px to its right. The
# pointer goes away before each picture, so that no tooltip covers a star.
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class LblEstrela {
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
    public static void Clique(int x, int y, int vezes) {
        SetCursorPos(x, y);
        System.Threading.Thread.Sleep(300);
        for (int i = 0; i < vezes; i++) {
            mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
            mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
            System.Threading.Thread.Sleep(120);
        }
    }
    // BGRA pixels of LockBits: the centres of the small blue things, "x,y"
    public static List<string> Azuis(byte[] px, int larg, int alt, int passo) {
        var azul = new bool[larg * alt];
        for (int y = 0; y < alt; y++) for (int x = 0; x < larg; x++) {
            int o = y * passo + 4 * x; int b = px[o], g = px[o + 1], r = px[o + 2];
            azul[y * larg + x] = b > 170 && r < 120 && b - r > 90 && g > 90 && g < 200;
        }
        var visto = new bool[larg * alt];
        var res = new List<string>();
        var pilha = new Stack<int>();
        for (int i = 0; i < larg * alt; i++) {
            if (!azul[i] || visto[i]) continue;
            int x0 = larg, x1 = -1, y0 = alt, y1 = -1, n = 0;
            visto[i] = true; pilha.Push(i);
            while (pilha.Count > 0) {
                int k = pilha.Pop(); int x = k % larg, y = k / larg; n++;
                if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
                int[] viz = { x > 0 ? k - 1 : -1, x < larg - 1 ? k + 1 : -1, k - larg, k + larg };
                foreach (int v in viz) {
                    if (v < 0 || v >= larg * alt || !azul[v] || visto[v]) continue;
                    visto[v] = true; pilha.Push(v);
                }
            }
            int w = x1 - x0 + 1, h = y1 - y0 + 1;
            if (w >= 8 && w <= 26 && h >= 8 && h <= 26 && n >= 20) res.Add(((x0 + x1) / 2) + "," + ((y0 + y1) / 2));
        }
        return res;
    }
}
"@
function Azuis-Janela($r) {
    # from 12 % of the width (the navigation and its icons are on the left) to the middle, below the display
    $x0 = $r.Esq + [int](($r.Dir - $r.Esq) * 0.12); $y0 = $r.Cima + [int](($r.Baixo - $r.Cima) * 0.2)
    $larg = $r.Esq + [int](($r.Dir - $r.Esq) / 2) - $x0; $alt = $r.Baixo - $y0
    $bmp = New-Object System.Drawing.Bitmap $larg, $alt, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x0, $y0, 0, 0, $bmp.Size)
    $g.Dispose()
    $d = $bmp.LockBits((New-Object System.Drawing.Rectangle 0, 0, $larg, $alt), 'ReadOnly', 'Format32bppArgb')
    $bytes = New-Object byte[] ($d.Stride * $alt)
    [System.Runtime.InteropServices.Marshal]::Copy($d.Scan0, $bytes, 0, $bytes.Length)
    $passo = $d.Stride
    $bmp.UnlockBits($d)
    $bmp.Dispose()
    foreach ($c in [LblEstrela]::Azuis($bytes, $larg, $alt, $passo)) {
        $xy = $c -split ','
        [pscustomobject]@{ X = $x0 + [int]$xy[0]; Y = $y0 + [int]$xy[1] }
    }
}
function Conta-Coluna($lista, $x) { @($lista | Where-Object { [math]::Abs($_.X - $x) -le 6 }).Count }
$env:LANGUAGE = 'pt'
$p = Start-Process -FilePath $Programa -ArgumentList '--demonstracao' -PassThru
$h = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $h -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    if ($p.HasExited) { break }
    $h = [LblEnsaio]::Janela($p.Id, 'LogBeamLink')
}
if ($h -eq [IntPtr]::Zero) { Write-Host 'SEM JANELA: estrela e sino'; $falhas++ } else {
    [void][LblEstrela]::ShowWindow($h, 3)
    Start-Sleep -Seconds 3
    [void][LblEnsaio]::SetForegroundWindow($h)
    Start-Sleep -Milliseconds 500
    $r = New-Object LblEnsaio+Rect
    [void][LblEnsaio]::GetWindowRect($h, [ref]$r)
    $longe = @(($r.Dir - 60), ($r.Baixo - 60))
    $a0 = @(Azuis-Janela $r)
    $sx = ($a0 | Measure-Object X -Minimum).Minimum
    $sy = ($a0 | Where-Object { [math]::Abs($_.X - $sx) -le 6 } | Measure-Object Y -Minimum).Minimum
    # the columns have fixed widths in main.rs: star 36 px, bell 32 px
    $bx = $sx + 34
    Foto-Ecra (Join-Path $Saida 'estrela-0-inicio.png')
    if (-not $sx) {
        Write-Host "SEM ESTRELAS ACESAS (azuis: $(($a0 | ForEach-Object { "$($_.X),$($_.Y)" }) -join ' '))"; $falhas++
    } else {
        $e0 = Conta-Coluna $a0 $sx
        Write-Host "estrela da primeira linha em $sx,$sy; sinos em x=$bx; estrelas acesas $e0, sinos acesos $(Conta-Coluna $a0 $bx)"
        $passos = @(
            @{ Nome = 'duplo clique na estrela'; X = $sx; Vezes = 2; Foto = 'estrela-1-duplo' },
            @{ Nome = 'um clique na estrela'; X = $sx; Vezes = 1; Foto = 'estrela-2-clique' },
            @{ Nome = 'duplo clique no sino'; X = $bx; Vezes = 2; Foto = 'estrela-3-sino-duplo' },
            @{ Nome = 'um clique no sino'; X = $bx; Vezes = 1; Foto = 'estrela-4-sino-clique' }
        )
        $antes = $a0
        foreach ($s in $passos) {
            $n0 = Conta-Coluna $antes $s.X
            [LblEstrela]::Clique($s.X, $sy, $s.Vezes)
            # the selection to a row further down (a lit star may not show on a selected row), the pointer away
            Start-Sleep -Milliseconds 800
            [LblEstrela]::Clique($sx + 400, $sy + 33 * 8, 1)
            [void][LblEstrela]::SetCursorPos($longe[0], $longe[1])
            Start-Sleep -Milliseconds 1200
            $depois = @(Azuis-Janela $r)
            Foto-Ecra (Join-Path $Saida "$($s.Foto).png")
            $n1 = Conta-Coluna $depois $s.X
            $certo = if ($s.Vezes -eq 2) { $n1 -eq $n0 } else { [math]::Abs($n1 - $n0) -eq 1 }
            Write-Host "$($s.Nome): acesas $n0 -> $n1 $(if ($certo) { 'certo' } else { 'ERRADO' })"
            if (-not $certo) { $falhas++ }
            $antes = $depois
        }

        # 6. Sorting by a click on a column title, 30 px above the first row: main.rs writes the order to the
        # activity log with the first three rows. The flag sorts by country and then, as the clicks before left it,
        # by callsign from Z to A.
        $ty = $sy - 30
        $ordens = @(
            @{ X = $sx + 130; Foto = 'ordem-1-indicativo'; Linha = 'sort: column 4 "Indicativo", ascending; first: *DX-NET-DEMO* | *ECHOTEST* | *EUROPA-DEMO*' },
            @{ X = $sx + 130; Foto = 'ordem-2-indicativo-desc'; Linha = 'sort: column 4 "Indicativo", descending; first: GM4DEMO | G4DEMO-R | F6DEMO' },
            @{ X = $sx + 67; Foto = 'ordem-3-bandeira'; Linha = 'sort: column 3 "", ascending; first: DL1DEMO | GM4DEMO | EA7DEMO-R' }
        )
        foreach ($o in $ordens) {
            $n = if (Test-Path $registo) { @(Get-Content -LiteralPath $registo -Encoding UTF8).Count } else { 0 }
            [LblEstrela]::Clique($o.X, $ty, 1)
            [void][LblEstrela]::SetCursorPos($longe[0], $longe[1])
            Start-Sleep -Milliseconds 1200
            Foto-Ecra (Join-Path $Saida "$($o.Foto).png")
            # @() around the whole "if": its output is unrolled, and one line alone would be a string (its [0] a letter)
            $novas = @(if (Test-Path $registo) {
                Get-Content -LiteralPath $registo -Encoding UTF8 | Select-Object -Skip $n | Where-Object { $_ -match ' sort: ' }
            })
            $certo = $novas.Count -eq 1 -and $novas[0].EndsWith($o.Linha)
            Write-Host "título em $($o.X),${ty}: $(if ($novas) { $novas -join ' / ' } else { 'sem linha sort:' }) $(if ($certo) { 'certo' } else { 'ERRADO' })"
            if (-not $certo) { $falhas++ }
        }
    }
    [void]$p.CloseMainWindow()
    Start-Sleep -Milliseconds 1500
    if (-not $p.HasExited) { $p.Kill() }
}
Remove-Item Env:LANGUAGE -ErrorAction SilentlyContinue

Write-Host "falhas: $falhas"
if ($falhas -gt 0) { exit 1 }
