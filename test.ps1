Add-Type @"
using System;
using System.Runtime.InteropServices;
public class KBT {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
  [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint idThread);
  [DllImport("user32.dll")] public static extern short GetKeyState(int vk);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, IntPtr extra);
  public static void CapsDown() { keybd_event(0x14, 0x3A, 1, IntPtr.Zero); }
  public static void CapsUp()   { keybd_event(0x14, 0x3A, 3, IntPtr.Zero); }
  public static void ShiftDown() { keybd_event(0x10, 0x2A, 0, IntPtr.Zero); }
  public static void ShiftUp()   { keybd_event(0x10, 0x2A, 2, IntPtr.Zero); }
}
"@

function Get-ActiveLangId {
  $fg = [KBT]::GetForegroundWindow()
  $tid = [KBT]::GetWindowThreadProcessId($fg, [IntPtr]::Zero)
  if ($tid -eq 0) { return -1 }
  return (([Int64][KBT]::GetKeyboardLayout($tid)) -band 0xFFFF)
}

# 1. Caps Lock -> layout switch
$before = Get-ActiveLangId
[KBT]::CapsDown(); [KBT]::CapsUp()
Start-Sleep -Milliseconds 400
$after1 = Get-ActiveLangId
[KBT]::CapsDown(); [KBT]::CapsUp()
Start-Sleep -Milliseconds 400
$after2 = Get-ActiveLangId
Write-Host "caps-layout: before=$before after1=$after1 after2=$after2"
if (($before -ne $after1) -and ($before -eq $after2)) { Write-Host "LAYOUT TOGGLE: OK" } else { Write-Host "LAYOUT TOGGLE: FAIL" }

# 2. Shift+Caps Lock -> переключение самого Caps Lock (регистр), раскладка не меняется
$capBefore = [KBT]::GetKeyState(0x14) -band 1
$layoutBefore = Get-ActiveLangId
[KBT]::ShiftDown()
Start-Sleep -Milliseconds 150
[KBT]::CapsDown(); [KBT]::CapsUp()
Start-Sleep -Milliseconds 150
[KBT]::ShiftUp()
Start-Sleep -Milliseconds 400
$capAfter = [KBT]::GetKeyState(0x14) -band 1
$layoutAfter = Get-ActiveLangId
# restore the original Caps Lock state
[KBT]::ShiftDown()
Start-Sleep -Milliseconds 150
[KBT]::CapsDown(); [KBT]::CapsUp()
Start-Sleep -Milliseconds 150
[KBT]::ShiftUp()
Write-Host "shift-caps: capBefore=$capBefore capAfter=$capAfter layoutBefore=$layoutBefore layoutAfter=$layoutAfter"
if (($capBefore -ne $capAfter) -and ($layoutBefore -eq $layoutAfter)) { Write-Host "SHIFT+CAPS: OK" } else { Write-Host "SHIFT+CAPS: FAIL" }