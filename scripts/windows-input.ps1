# Run input-helper via reliable -Command call-operator. ASCII only.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = 'C:\StudentGuard-test'
Remove-Item "$dir\input-done.txt" -Force -ErrorAction SilentlyContinue
$a = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-WindowStyle Hidden -NoProfile -ExecutionPolicy Bypass -Command "& C:\StudentGuard-test\windows-input-helper.ps1"'
$p = New-ScheduledTaskPrincipal -UserId 'Administrator' -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'SGIn' -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName 'SGIn'
Start-Sleep -Seconds 20
if (Test-Path "$dir\input-done.txt") { Write-Host 'INPUT_DONE' } else { Write-Host 'NO_INPUT_DONE' }
Unregister-ScheduledTask -TaskName 'SGIn' -Confirm:$false -ErrorAction SilentlyContinue
