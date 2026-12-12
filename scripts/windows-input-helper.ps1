# GUI input helper: SendInput clicks + keybd_event hotkeys (reliable). ASCII only.
$dir = 'C:\StudentGuard-test'
$log = "$dir\input-done.txt"
try {
  Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Inp {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, int e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, int extra);
  public static void Click(int x, int y) { SetCursorPos(x, y); mouse_event(2, 0, 0, 0, 0); System.Threading.Thread.Sleep(50); mouse_event(4, 0, 0, 0, 0); }
  public static void RClick(int x, int y) { SetCursorPos(x, y); mouse_event(8, 0, 0, 0, 0); System.Threading.Thread.Sleep(50); mouse_event(16, 0, 0, 0, 0); }
  public static void Key(byte vk) { keybd_event(vk, 0, 0, 0); System.Threading.Thread.Sleep(30); keybd_event(vk, 0, 2, 0); }
  [DllImport("user32.dll")] public static extern short VkKeyScan(char ch);
  public static void Type(string s) { foreach (char c in s) { short v = VkKeyScan(c); byte vk = (byte)(v & 0xff); bool sh = (v & 0x100) != 0; if (sh) keybd_event(0x10, 0, 0, 0); keybd_event(vk, 0, 0, 0); System.Threading.Thread.Sleep(20); keybd_event(vk, 0, 2, 0); if (sh) keybd_event(0x10, 0, 2, 0); System.Threading.Thread.Sleep(20); } }
  public static void CtrlAltB() { keybd_event(0x11, 0, 0, 0); keybd_event(0x12, 0, 0, 0); keybd_event(0x42, 0, 0, 0); System.Threading.Thread.Sleep(50); keybd_event(0x42, 0, 2, 0); keybd_event(0x12, 0, 2, 0); keybd_event(0x11, 0, 2, 0); }
}
"@
  foreach ($line in Get-Content "$dir\input.txt") {
    $p = $line -split ' '
    switch ($p[0]) {
      'click' { [Inp]::Click([int]$p[1], [int]$p[2]) }
      'rclick' { [Inp]::RClick([int]$p[1], [int]$p[2]) }
      'hotkey' { [Inp]::CtrlAltB() }
      'key' { [Inp]::Key([byte]::Parse($p[1])) }
      'text' { [Inp]::Type($p[1]) }
      'sleep' { Start-Sleep -Milliseconds ([int]$p[1]) }
    }
  }
  'DONE' | Set-Content $log
} catch {
  ('ERR=' + $_.Exception.Message) | Set-Content $log
}
