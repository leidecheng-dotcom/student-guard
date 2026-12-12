# StudentGuard Windows 验收脚本（在 Windows 测试机 PowerShell 运行）
# 用法: powershell -ExecutionPolicy Bypass -File windows-acceptance.ps1 [-Exe <路径>]
param([string]$Exe = "C:\StudentGuard-test\student-guard.exe")
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = "Stop"
Write-Host "=== StudentGuard Windows 验收 ==="
if (-not (Test-Path $Exe)) { Write-Host "FAIL: 找不到 $Exe"; exit 1 }

# 1. 平台自检（GUI 子系统用 Start-Process 重定向捕获 stdout）
$out = Join-Path $env:TEMP "sg-selftest.json"
if (Test-Path $out) { Remove-Item $out -Force }
Start-Process -FilePath $Exe -ArgumentList "--selftest" -Wait -NoNewWindow -RedirectStandardOutput $out
$json = Get-Content $out -Raw
Write-Host "自检输出: $json"
$r = $json | ConvertFrom-Json

$pass = $true
function Check($name, $cond) {
  if ($cond) { Write-Host "PASS: $name" } else { Write-Host "FAIL: $name"; $script:pass = $false }
}
Check "进程枚举 (count>0)" ($r.process_count -gt 0)
Check "截屏 (bytes>0)" ($r.screenshot_bytes -gt 0)
Check "网址采集 (count>=0)" ($r.url_count -ge 0)
Check "活动窗口可读" ($null -ne $r.active_window)
Write-Host ("进程数={0} 截屏字节={1} 网址数={2} AFK={3}s" -f $r.process_count, $r.screenshot_bytes, $r.url_count, $r.afk_seconds)

if ($pass) { Write-Host "=== 平台层验收通过 ===" } else { Write-Host "=== 存在失败项 ==="; exit 1 }

# 2. 提示 GUI 手动验收
Write-Host ""
Write-Host "接下来手动验收（双击 exe 或 Start-Process $Exe）："
Write-Host "  - 设置监护人密码 -> 托盘/热键 Ctrl+Alt+B 调出面板需密码"
Write-Host "  - 应用管控：白名单模式启动 notepad -> 宽限期后被终止，状态页有 kill 事件"
Write-Host "  - 时间管控：每日上限设 1 分钟 -> 锁屏遮罩；视力保护休息倒计时"
Write-Host "  - 设置启用截屏(>=60s)/网址记录 -> 截屏页有图、网址页有记录"