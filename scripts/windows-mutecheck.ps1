# 在交互桌面会话读取系统静音状态（计划任务）。ASCII only.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = 'C:\StudentGuard-test'
Remove-Item "$dir\mute.txt" -Force -ErrorAction SilentlyContinue
$a = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-WindowStyle Hidden -NoProfile -ExecutionPolicy Bypass -Command "& C:\StudentGuard-test\mute-check-helper.ps1"'
$p = New-ScheduledTaskPrincipal -UserId 'Administrator' -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'SGMute' -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName 'SGMute'
Start-Sleep -Seconds 6
if (Test-Path "$dir\mute.txt") { Get-Content "$dir\mute.txt" -Raw | Write-Host } else { Write-Host 'NO_MUTE' }
Unregister-ScheduledTask -TaskName 'SGMute' -Confirm:$false -ErrorAction SilentlyContinue