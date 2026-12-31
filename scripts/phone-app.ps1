# Build the Android app and put it where dibs hands it to your phone.
# dibs can stay open. The phone shows "Update" as soon as it sees the new version.
$ErrorActionPreference = 'Stop'
$android = Join-Path (Split-Path $PSScriptRoot) 'android'
$dibs = if ($env:DIBS_HOME) { $env:DIBS_HOME } else { Join-Path $env:LOCALAPPDATA 'dibs' }

(Get-Process -Id $PID).PriorityClass = 'BelowNormal'
Push-Location $android
# Not a daemon: it would stay in memory, and at the wrong priority.
try { & .\gradlew.bat --console=plain --quiet --no-daemon --max-workers=2 :app:assembleRelease } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { throw 'The phone app did not build.' }

$built = Join-Path $android 'app\build\outputs\apk\release'
$app = (Get-Content "$built\output-metadata.json" -Raw | ConvertFrom-Json).elements[0]
$to = Join-Path $dibs 'phone-app'
New-Item -ItemType Directory -Force $to | Out-Null
# Under another name first, so your phone never gets half a file.
Copy-Item (Join-Path $built $app.outputFile) "$to\new.tmp" -Force
Move-Item "$to\new.tmp" "$to\dibs-$($app.versionCode).apk" -Force
"Phone app $($app.versionName) is ready. Open dibs on your phone and press Update."
