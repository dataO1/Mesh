# Starts mesh-cue and mesh-player on Windows, each once with nothing there yet
# and once with a database from January 2026 (mesh.db, made by the test
# old_database_file in crates/mesh-core/src/db/schema.rs).
#
#   packaging/windows-start-test/test.ps1 <folder with the .zip packages>
#
# A program passes if its window is open after a while and nothing went wrong
# so far. Logs and pictures of the screen are in start-test.
param([Parameter(Mandatory)][string]$Packages)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

$out = New-Item -ItemType Directory -Force start-test
$collection = Join-Path ([Environment]::GetFolderPath('MyMusic')) 'mesh-collection'
$failed = $false

function Save-Screen($file) {
    try {
        $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $picture = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height
        [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size)
        $picture.Save($file)
    } catch { Write-Host "  no picture: $_" }
}

function Test-Start($program, $case) {
    $name = "$program-$case"
    Write-Host "==> $name"
    $log = Join-Path $out "$name.log"
    $exe = Join-Path $PWD "programs/$program/$program.exe"
    $process = Start-Process $exe -PassThru -RedirectStandardError $log -RedirectStandardOutput "$log.out" -WorkingDirectory (Split-Path $exe)
    $null = $process.Handle # otherwise the exit code is not known later

    # The window first, then some time to load
    for ($i = 0; $i -lt 60 -and -not $process.HasExited; $i++) {
        $process.Refresh()
        if ($process.MainWindowTitle) { break }
        Start-Sleep 1
    }
    if (-not $process.HasExited) { Start-Sleep 15 }
    $process.Refresh()
    $responding = $process.Responding
    Save-Screen (Join-Path $out "$name.png")

    $problem = $null
    if ($process.HasExited) { $problem = "ended by itself with code $($process.ExitCode)" }
    # The window that reports an error is called "Mesh Cue" or "Mesh Player"
    elseif ($process.MainWindowTitle -ne 'Mesh') { $problem = "shows the window '$($process.MainWindowTitle)' instead of 'Mesh'" }
    elseif (-not $responding) { $problem = 'does not respond' }
    elseif (Select-String -Path $log -Pattern 'panicked at' -Quiet) { $problem = 'has an error in its log' }
    elseif ($case -eq 'old-database' -and -not (Select-String -Path $log -Pattern 'Opening database' -Quiet)) { $problem = 'did not open the database' }

    if (-not $process.HasExited) { Stop-Process $process -Force; $process.WaitForExit() }
    Write-Host "::group::Log of $name"
    Get-Content $log -Tail 80 | Write-Host
    Write-Host '::endgroup::'
    if ($problem) {
        Write-Host "::error::$name $problem"
        $script:failed = $true
    } else { Write-Host '  starts' }
}

foreach ($program in 'mesh-cue', 'mesh-player') {
    Expand-Archive "$Packages/${program}_win.zip" programs -Force
    foreach ($case in 'empty', 'old-database') {
        if (Test-Path $collection) { Remove-Item -Recurse -Force $collection }
        if ($case -eq 'old-database') {
            New-Item -ItemType Directory $collection | Out-Null
            Copy-Item "$PSScriptRoot/mesh.db" $collection
        }
        Test-Start $program $case
    }
}
if ($failed) { exit 1 }
