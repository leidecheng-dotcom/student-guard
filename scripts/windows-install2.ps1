# Clean kill + silent install via inline -Command (elevated interactive). ASCII only.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = 'C:\StudentGuard-test'
Remove-Item "$dir\install2.txt" -Force -ErrorAction SilentlyContinue
$cmd = 'Get-Process student-guard -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep -Seconds 2; Start-Process -FilePath ''C:\StudentGuard-test\StudentGuard-setup.exe'' -ArgumentList ''/S'' -Wait; Start-Sleep -Seconds 2; $wv=(Get-ItemProperty ''HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'' -ErrorAction SilentlyContinue).pv; (''EXE='' + (Get-Item ''C:\Program Files\StudentGuard\student-guard.exe'').LastWriteTime.ToString(''HH:mm:ss'') + '' WEBVIEW2='' + $wv) | Set-Content ''C:\StudentGuard-test\install2.txt'''
$a = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ('-NoProfile -Command "' + $cmd + '"')
$p = New-ScheduledTaskPrincipal -UserId 'Administrator' -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName 'SGInst2' -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName 'SGInst2'
Start-Sleep -Seconds 16
if (Test-Path "$dir\install2.txt") { Get-Content "$dir\install2.txt" -Raw | Write-Host } else { Write-Host 'NO_INSTALL_LOG' }
Unregister-ScheduledTask -TaskName 'SGInst2' -Confirm:$false -ErrorAction SilentlyContinue
