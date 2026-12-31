# Build dibs and copy it to %LOCALAPPDATA%\Programs\dibs, with a Start menu entry.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$to = Join-Path $env:LOCALAPPDATA 'Programs\dibs'

if (Get-Process dibs-app -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$to\*" }) {
    throw 'dibs is open. Close it first, then run this again.'
}
(Get-Process -Id $PID).PriorityClass = 'BelowNormal'   # cargo inherits it
Push-Location $root
try { cargo build --release -p dibs-app -p dibs-cli } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }

New-Item -ItemType Directory -Force $to | Out-Null
Copy-Item "$root\target\release\dibs.exe", "$root\target\release\dibs-app.exe" $to -Force

$link = (New-Object -ComObject WScript.Shell).CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\dibs.lnk")
$link.TargetPath = "$to\dibs-app.exe"
$link.IconLocation = "$to\dibs-app.exe,0"
$link.Save()
# Windows keeps old icons around until it is told to look again.
& "$env:SystemRoot\System32\ie4uinit.exe" -show

# Edit PATH in the registry directly, so entries like %USERPROFILE% stay as they are.
$key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
$path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
if (($path -split ';') -notcontains $to) {
    $key.SetValue('Path', (($path.TrimEnd(';'), $to | Where-Object { $_ }) -join ';'), 'ExpandString')
    # Any call like this one tells Windows that the environment changed.
    [Environment]::SetEnvironmentVariable('DIBS_INSTALL', $null, 'User')
    'Added dibs to your PATH. Open a new terminal to use it.'
}
$key.Close()
"Installed to $to"

# The phone app too, when this PC can build it. Not having it is no reason to fail.
if ($env:JAVA_HOME -and $env:ANDROID_HOME) {
    'Building the phone app...'
    try { & "$PSScriptRoot\phone-app.ps1" } catch { "The phone app was left as it was: $_" }
}
