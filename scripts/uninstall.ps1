#Requires -Version 5.1
$ErrorActionPreference = 'Stop'

$AppId = 'io.github.harikahono.Pink'
$TaskName = 'Pink'
$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\Pink'
$Shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Pink.lnk'
$AumidKey = "HKCU:\Software\Classes\AppUserModelId\$AppId"

if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
    Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
}
Get-Process -Name pink -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

Remove-Item -Path $Shortcut -Force -ErrorAction SilentlyContinue
Remove-Item -Path $AumidKey -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path $InstallDir -Recurse -Force -ErrorAction SilentlyContinue

$UserPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if ($UserPath) {
    $Parts = $UserPath -split ';' | Where-Object {
        $_ -and ($_.TrimEnd('\') -ne $InstallDir.TrimEnd('\'))
    }
    [Environment]::SetEnvironmentVariable('Path', ($Parts -join ';'), 'User')
}

Write-Host 'pink: uninstalled. ~/Drops and %APPDATA%\pink\token were kept.'
