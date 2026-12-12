#!/usr/bin/env bash
# 部署 StudentGuard 到 Windows 测试机并跑平台自检。
set -euo pipefail
cd "$(dirname "$0")/.."
EXE="target/x86_64-pc-windows-gnu/release/student-guard.exe"
if [[ ! -f "$EXE" ]]; then echo "找不到 $EXE，先运行 cargo zigbuild"; exit 1; fi
echo "=== 部署 exe ($(du -h "$EXE" | cut -f1)) ==="
scp -o BatchMode=yes "$EXE" windows-test:C:/StudentGuard-test/student-guard.exe
scp -o BatchMode=yes scripts/windows-acceptance.ps1 windows-test:C:/StudentGuard-test/windows-acceptance.ps1
echo "=== 远端验收 ==="
ssh -o BatchMode=yes windows-test 'powershell -ExecutionPolicy Bypass -File C:\StudentGuard-test\windows-acceptance.ps1 -Exe C:\StudentGuard-test\student-guard.exe' 2>&1 | grep -v -i 'post-quantum\|store now\|upgraded\|openssh.com/pq\|^\*\*'