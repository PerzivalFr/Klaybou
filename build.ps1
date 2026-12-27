$ErrorActionPreference = 'Stop'
$net = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$refs = 'System.dll', 'System.Core.dll', 'System.Drawing.dll', 'System.Windows.Forms.dll', 'System.Web.Extensions.dll', 'System.Xaml.dll', 'WPF\System.Speech.dll', 'WPF\UIAutomationClient.dll', 'WPF\UIAutomationTypes.dll',
        'WPF\WindowsBase.dll', 'WPF\PresentationCore.dll', 'WPF\PresentationFramework.dll', 'System.Runtime.dll', 'Microsoft.CSharp.dll', 'System.Runtime.InteropServices.WindowsRuntime.dll' | ForEach-Object { "/r:$net\$_" }
$refs += 'Windows.Foundation.winmd', 'Windows.Media.winmd' | ForEach-Object { "/r:$env:WINDIR\System32\WinMetadata\$_" }
$resources = Get-ChildItem "$PSScriptRoot\art\sprites\*.png", "$PSScriptRoot\lang\*.txt", "$PSScriptRoot\art\icon\klaybou.ico" | ForEach-Object { "/resource:$($_.FullName),$($_.Name)" }
$common = @('/nologo', '/optimize', '/codepage:65001', '/platform:x64') + $refs + $resources + (Get-ChildItem "$PSScriptRoot\src\*.cs").FullName

# Trop d'images pour une ligne de commande Windows : les options passent par un fichier.
$options = [IO.Path]::GetTempFileName()
try {
    ($common | Select-Object -Skip 1 | ForEach-Object { '"' + $_ + '"' }) | Out-File $options -Encoding utf8
    & "$net\csc.exe" /nologo /noconfig /target:winexe "/win32icon:$PSScriptRoot\art\icon\klaybou.ico" "/out:$PSScriptRoot\Klaybou.exe" "@$options"
} finally { Remove-Item $options }
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Write-Output "OK : $PSScriptRoot\Klaybou.exe"
