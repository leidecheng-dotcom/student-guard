# Capture via -Command call-operator with unquoted no-space helper path. ASCII only.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = 'C:\StudentGuard-test'
Remove-Item "$dir\shot.png", "$dir\shot.txt" -Force -ErrorAction SilentlyContinue
$a = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-WindowStyle Hidden -NoProfile -ExecutionPolicy Bypass -Command "& C:\StudentGuard-test\shot-helper.ps1"'
$p = New-ScheduledTaskPrincipal -UserId 'Administrator' -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'SGS2' -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName 'SGS2'
Start-Sleep -Seconds 7
if (Test-Path "$dir\shot.txt") { Get-Content "$dir\shot.txt" -Raw | Write-Host } else { Write-Host 'NO_SHOT' }
$i = Get-ScheduledTaskInfo -TaskName 'SGS2'
Write-Host ("LastResult=" + $i.LastTaskResult)
Unregister-ScheduledTask -TaskName 'SGS2' -Confirm:$false -ErrorAction SilentlyContinue
