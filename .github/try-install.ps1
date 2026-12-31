param($Program, $Shots)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class Hand {
    public struct Box { public int L, T, R, B; }
    delegate bool Each(IntPtr w, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr p);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, out Box b);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr w, StringBuilder t, int n);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    public static List<string> Windows() {
        var all = new List<string>();
        EnumWindows((w, p) => { Box b; var t = new StringBuilder(200); if (IsWindowVisible(w) && GetWindowRect(w, out b)) { GetWindowText(w, t, 200); all.Add(t + "|" + b.L + "|" + b.T + "|" + (b.R - b.L) + "|" + (b.B - b.T)); } return true; }, IntPtr.Zero);
        return all;
    }
    public static void Click(int x, int y) { SetCursorPos(x - 4, y); System.Threading.Thread.Sleep(150); SetCursorPos(x, y); System.Threading.Thread.Sleep(350); mouse_event(2, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(60); mouse_event(4, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(900); }
}
'@
New-Item -ItemType Directory -Force $Shots | Out-Null
$script:count = 0
function Save-Screen($name) {
    $area = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $picture = New-Object Drawing.Bitmap $area.Width, $area.Height
    [Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
    $script:count++
    $picture.Save(("{0}\{1:00}-{2}.png" -f $Shots, $script:count, $name))
}
function Find-Window($title, $wide) {
    foreach ($try in 1..60) {
        foreach ($line in [Hand]::Windows()) { $p = $line.Split('|'); if ($p[0] -like $title -and [Math]::Abs([int]$p[3] - $wide) -lt 40) { return [int]$p[1], [int]$p[2], [int]$p[3], [int]$p[4] } }
        Start-Sleep -Milliseconds 500
    }
    Save-Screen 'missing'; [Hand]::Windows() | Out-Host; throw "no window: $title $wide"
}
function Test-That($what, $good) { if (-not $good) { Save-Screen 'failed'; throw "FAILED: $what" }; "ok   $what" }
function Wait-Until($test) { foreach ($try in 1..40) { if (& $test) { return $true }; Start-Sleep -Milliseconds 500 }; $false }
function Read-Target($link) { (New-Object -ComObject WScript.Shell).CreateShortcut($link).TargetPath }

$data = "$env:LOCALAPPDATA\Klaybou"; $menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs"
New-Item -ItemType Directory -Force "$env:USERPROFILE\.claude", "$env:USERPROFILE\.codex\sessions", 'C:\My games' | Out-Null
Start-Process $Program
$w = Find-Window 'Klaybou' 780; Start-Sleep 1; Save-Screen 'install'
[Hand]::Click($w[0] + 620, $w[1] + 160)
[Hand]::Click($w[0] + 246, $w[1] + $w[3] - 60)
Save-Screen 'choices'
[Hand]::Click($w[0] + 682, $w[1] + $w[3] - 121)
Start-Sleep 3; Save-Screen 'picker'
[Windows.Forms.SendKeys]::SendWait('C:\My games{ENTER}'); Start-Sleep 2; Save-Screen 'picked'
$left = [Hand]::Windows() | Where-Object { $_ -like 'Choose where to install Klaybou*' }
if ($left) { [Windows.Forms.SendKeys]::SendWait('{ENTER}'); Start-Sleep 2; Save-Screen 'picked-again' }
$w = Find-Window 'Klaybou' 780
[Hand]::Click($w[0] + 696, $w[1] + $w[3] - 62)
$place = 'C:\My games\Klaybou\Klaybou.exe'
Test-That 'the program is in the chosen folder' (Wait-Until { Test-Path $place })
Test-That 'it runs from there' (Wait-Until { (Get-Process Klaybou -ErrorAction SilentlyContinue).Path -contains $place })
$s = Find-Window 'Klaybou settings' 1000; Start-Sleep 2; Save-Screen 'help'
$text = Get-Content "$data\settings.txt"
Test-That 'Codex is not followed' ($text -contains 'codex-follows=no')
Test-That 'Claude is followed' ($text -contains 'follows=yes')
Test-That 'the mascot is off' ($text -contains 'mascot=Off')
Test-That 'the folder is remembered' ($text -contains 'installed=C:\My games\Klaybou')
Test-That 'it starts with Windows' ((Read-Target "$menu\Startup\Klaybou.lnk") -eq $place)
Test-That 'it is in the Start menu' ((Read-Target "$menu\Klaybou.lnk") -eq $place)
[Hand]::Click($s[0] + 127, $s[1] + 86); Save-Screen 'general'
[Hand]::Click($s[0] + 870, $s[1] + 507); $c = Find-Window 'Klaybou' 536; Start-Sleep 1; Save-Screen 'confirm'
[Hand]::Click($c[0] + 445, $c[1] + 148)
Test-That 'the program and its folder are gone' (Wait-Until { -not (Test-Path 'C:\My games\Klaybou') })
Test-That 'the folder it was put in is still there' (Test-Path 'C:\My games')
Test-That 'the shortcuts and the settings are gone' (-not (Test-Path "$menu\Klaybou.lnk") -and -not (Test-Path "$menu\Startup\Klaybou.lnk") -and -not (Test-Path "$data\settings.txt"))
Save-Screen 'uninstalled'; Get-ChildItem $data -Recurse -ErrorAction SilentlyContinue | Out-Host

$old = "$env:LOCALAPPDATA\Programs\Klaybou"; New-Item -ItemType Directory -Force $old, $data | Out-Null
Invoke-WebRequest https://github.com/PerzivalFr/Klaybou/releases/download/1.4.4/Klaybou.exe -OutFile "$old\Klaybou.exe" -UseBasicParsing
Set-Content "$data\settings.txt" 'name=Bob', 'color=#12AB9F', 'hat=santa', 'spot=Top', 'launch=Windows', 'guided=yes', 'language=en'
Start-Process "$old\Klaybou.exe"; Start-Sleep 8; Save-Screen 'version-1.4.4'
Start-Process $Program; $c = Find-Window 'Klaybou' 536; Start-Sleep 1; Save-Screen 'replace'
[Hand]::Click($c[0] + 448, $c[1] + $c[3] - 62)
$new = (Get-FileHash $Program).Hash
Test-That '1.4.4 is replaced' (Wait-Until { (Get-FileHash "$old\Klaybou.exe" -ErrorAction SilentlyContinue).Hash -eq $new })
Test-That 'the new one runs, alone' (Wait-Until { @(Get-Process Klaybou -ErrorAction SilentlyContinue).Count -eq 1 -and (Get-Process Klaybou).Path -eq "$old\Klaybou.exe" })
Start-Sleep 3; Save-Screen 'replaced'
$text = Get-Content "$data\settings.txt"
Test-That 'the settings are kept' (-not ('name=Bob', 'color=#12AB9F', 'hat=santa' | Where-Object { $text -notcontains $_ }))
Get-Process Klaybou | Stop-Process -Force
