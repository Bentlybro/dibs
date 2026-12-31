# Install the download as a person would, open it, install over it, and take it
# off again. The board has to survive all of that.
$ErrorActionPreference = 'Stop'
$setup = (Get-Item download\dibs-*-windows-setup.exe).FullName
$to = "$env:LOCALAPPDATA\Programs\dibs"
$board = "$env:LOCALAPPDATA\dibs\board.db"
$quiet = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'

function Invoke-Setup($file, $log) {
    $p = Start-Process $file -ArgumentList ($quiet + "/LOG=$PWD\$log") -PassThru -Wait
    $p.ExitCode
}
function Get-Path { [string][Environment]::GetEnvironmentVariable('Path', 'User') }

$before = Get-Path
if ((Invoke-Setup $setup 'first.log') -ne 0) { Get-Content first.log -Tail 40; throw 'It did not install.' }
if (-not (Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\dibs.lnk")) { throw 'It is not in the Start menu.' }
if ((Get-Path) -notlike "*$to*") { throw 'dibs is not on the PATH.' }
& "$to\dibs.exe" help | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'The dibs command does not work.' }

$app = Start-Process "$to\dibs-app.exe" -PassThru
foreach ($i in 1..30) {
    Start-Sleep 1
    $app.Refresh()
    if ($app.HasExited) { throw "dibs closed by itself with $($app.ExitCode)." }
    if ($app.MainWindowHandle -ne 0) { break }
}
if ($app.MainWindowTitle -ne 'dibs') { throw "The window is called '$($app.MainWindowTitle)'." }
Start-Sleep 5
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$picture = New-Object Drawing.Bitmap $screen.Width, $screen.Height
[Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
$picture.Save("$PWD\window.png")

if ((Invoke-Setup $setup 'open.log') -eq 0) { throw 'It installed over a running dibs, which cuts off workers.' }
if ($app.HasExited) { throw 'The installer closed dibs.' }
Stop-Process $app.Id
$app.WaitForExit()

if ((Invoke-Setup $setup 'again.log') -ne 0) { Get-Content again.log -Tail 40; throw 'It did not update.' }
if (([regex]::Matches((Get-Path), [regex]::Escape($to))).Count -ne 1) { throw 'It is on the PATH twice.' }
if ((Invoke-Setup "$to\unins000.exe" 'off.log') -ne 0) { throw 'It did not uninstall.' }
Start-Sleep 3
if (Test-Path "$to\dibs-app.exe") { throw 'dibs is still there.' }
if ((Get-Path).Trim(';') -ne $before.Trim(';')) { throw "The PATH changed: '$before' became '$(Get-Path)'." }
if (-not (Test-Path $board)) { throw 'The board is gone.' }
'Installed, opened, updated and uninstalled. The board is still there.'
