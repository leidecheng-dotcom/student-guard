# Short inline launch only. ASCII only.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = 'C:\StudentGuard-test'
Remove-Item "$dir\lc.txt" -Force -ErrorAction SilentlyContinue
$cmd = 'Start-Process ''C:\Program Files\StudentGuard\student-guard.exe''; Start-Sleep 4; (Get-Process student-guard -ErrorAction SilentlyContinue | Measure-Object).Count | Set-Content ''C:\StudentGuard-test\lc.txt'''
$a = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ('-WindowStyle Hidden -NoProfile -Command "' + $cmd + '"')
$p = New-ScheduledTaskPrincipal -UserId 'Administrator' -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'SGLo' -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName 'SGLo'
Start-Sleep -Seconds 9
if (Test-Path "$dir\lc.txt") { Write-Host ("COUNT=" + (Get-Content "$dir\lc.txt" -Raw)) } else { Write-Host 'NO_LC' }
Unregister-ScheduledTask -TaskName 'SGLo' -Confirm:$false -ErrorAction SilentlyContinue
