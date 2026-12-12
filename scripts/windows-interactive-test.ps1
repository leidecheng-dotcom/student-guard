# Run selftest in the INTERACTIVE desktop session (screen/foreground window need it).
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$dir = "C:\StudentGuard-test"
$bat = Join-Path $dir "selftest.bat"
$out = Join-Path $dir "st-interactive.json"
if (Test-Path $out) { Remove-Item $out -Force }
Set-Content -Path $bat -Value ('"' + $dir + '\student-guard.exe" --selftest > "' + $out + '" 2>&1') -Encoding ASCII
$a = New-ScheduledTaskAction -Execute "cmd.exe" -Argument "/c $bat"
$p = New-ScheduledTaskPrincipal -UserId "Administrator" -LogonType Interactive -RunLevel Highest
Register-ScheduledTask -TaskName "SGSelftest" -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask -TaskName "SGSelftest"
Start-Sleep -Seconds 8
if (Test-Path $out) {
  $json = Get-Content $out -Raw
  Write-Host "INTERACTIVE SELFTEST: $json"
  $r = $json | ConvertFrom-Json
  Write-Host ("process={0} screenshot_bytes={1} urls={2} active={3} afk={4}" -f $r.process_count, $r.screenshot_bytes, $r.url_count, ($r.active_window -join '/'), $r.afk_seconds)
  if ($r.screenshot_bytes -gt 0) { Write-Host "PASS: screenshot in interactive session" } else { Write-Host "FAIL: screenshot still 0" }
  if ($null -ne $r.active_window) { Write-Host "PASS: active window readable" } else { Write-Host "NOTE: active window null (desktop may be locked)" }
} else {
  Write-Host "FAIL: no output produced"
}
Unregister-ScheduledTask -TaskName "SGSelftest" -Confirm:$false -ErrorAction SilentlyContinue