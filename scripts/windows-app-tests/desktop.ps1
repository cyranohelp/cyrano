<#
.SYNOPSIS
What scripts/windows-app-tests.sh does and reads on Windows itself, which Git
Bash cannot: one action per run, named by its first argument.

.DESCRIPTION
  desktop.ps1 PressKey <virtual key> | ReleaseKey <virtual key>
    Presses or releases a key, as the keyboard does.
  desktop.ps1 ClickMiddleOfScreen
    Moves the pointer to the middle of the primary display and clicks there,
    holding the primary button for 0.3 s.
  desktop.ps1 HasWindow <title>
    Fails unless a visible top-level window has that title.
  desktop.ps1 ProcessHasWindow <process ID>
    Fails unless the process has a visible top-level window.
  desktop.ps1 KnownFolders
    Prints the user's Local AppData, then the user's Start menu programs,
    which Windows makes from the user's profile, USERPROFILE, even when they
    do not exist yet.
  desktop.ps1 Processes <executable>
    Prints each process that runs from that executable: its ID, then its
    command line.
  desktop.ps1 StopProcesses <executable>
    Ends every process that runs from that executable.
  desktop.ps1 RegistryString <key> <name>
    Prints the value of that name under that key of the current user, with
    its type, as "<type> <data>", or nothing when there is none.
  desktop.ps1 HasRegistryKey <key>
    Fails unless that key of the current user exists.
  desktop.ps1 Screenshot <PNG file>
    Saves a screenshot of the primary display, in its own pixels, with the
    layered windows that BitBlt leaves out without CAPTUREBLT. The desktop
    app's overlay and panel leave themselves out of every capture.

Runs in Windows PowerShell 5.1 (powershell.exe), whose .NET compiles the
calls to Windows.
#>
$ErrorActionPreference = 'Stop'
$action, $arguments = $args
# An array, even of one argument.
$arguments = @($arguments)

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Drawing;
using System.Drawing.Imaging;
using System.Text;

public static class CyranoTestDesktop {
    [DllImport("user32.dll")]
    public static extern void keybd_event(byte virtualKey, byte scanCode, uint flags, UIntPtr extraInfo);
    [DllImport("user32.dll")]
    public static extern void mouse_event(uint flags, int x, int y, uint data, UIntPtr extraInfo);

    delegate bool EnumWindowsCallback(IntPtr window, IntPtr parameter);
    [DllImport("user32.dll")]
    static extern bool EnumWindows(EnumWindowsCallback callback, IntPtr parameter);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetWindowTextW(IntPtr window, StringBuilder text, int maximumCount);
    [DllImport("user32.dll")]
    static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")]
    static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);
    [DllImport("user32.dll")]
    static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")]
    static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")]
    static extern IntPtr GetDC(IntPtr window);
    [DllImport("user32.dll")]
    static extern int ReleaseDC(IntPtr window, IntPtr deviceContext);
    [DllImport("gdi32.dll")]
    static extern bool BitBlt(IntPtr destination, int x, int y, int width, int height, IntPtr source, int sourceX, int sourceY, int operation);

    public static void SaveScreenshot(string path) {
        // Per-monitor aware, so that the display's size is in its own pixels.
        SetProcessDpiAwarenessContext(new IntPtr(-4));
        int width = GetSystemMetrics(0), height = GetSystemMetrics(1);
        using (Bitmap bitmap = new Bitmap(width, height)) {
            using (Graphics graphics = Graphics.FromImage(bitmap)) {
                IntPtr destination = graphics.GetHdc();
                IntPtr screen = GetDC(IntPtr.Zero);
                // SRCCOPY and CAPTUREBLT.
                BitBlt(destination, 0, 0, width, height, screen, 0, 0, 0x00CC0020 | 0x40000000);
                ReleaseDC(IntPtr.Zero, screen);
                graphics.ReleaseHdc(destination);
            }
            bitmap.Save(path, ImageFormat.Png);
        }
    }

    // Whether a visible top-level window has the title, when given, and
    // belongs to the process, when given. A process may have hidden windows
    // of the same title, such as the tray icon's: only a visible one counts.
    public static bool HasVisibleWindow(string title, uint processId) {
        bool found = false;
        EnumWindows((window, parameter) => {
            if (!IsWindowVisible(window)) {
                return true;
            }
            StringBuilder text = new StringBuilder(256);
            GetWindowTextW(window, text, text.Capacity);
            uint windowProcessId;
            GetWindowThreadProcessId(window, out windowProcessId);
            found = (string.IsNullOrEmpty(title) || text.ToString() == title) && (processId == 0 || windowProcessId == processId);
            return !found;
        }, IntPtr.Zero);
        return found;
    }
}
'@

$keyUp = 0x0002
$mouseMove = 0x0001
$mouseLeftDown = 0x0002
$mouseLeftUp = 0x0004
$mouseAbsolute = 0x8000

# The WQL filter of the processes that run from $Executable.
function ExecutablePathFilter([string]$Executable) {
    $escapedPath = [System.IO.Path]::GetFullPath($Executable).Replace('\', '\\').Replace("'", "\'")
    "ExecutablePath = '$escapedPath'"
}

switch ($action) {
    'PressKey' {
        [CyranoTestDesktop]::keybd_event([byte]$arguments[0], 0, 0, [UIntPtr]::Zero)
    }
    'ReleaseKey' {
        [CyranoTestDesktop]::keybd_event([byte]$arguments[0], 0, $keyUp, [UIntPtr]::Zero)
    }
    'ClickMiddleOfScreen' {
        # Absolute coordinates run from 0 to 65535 across the primary display,
        # whatever its scale.
        [CyranoTestDesktop]::mouse_event($mouseMove -bor $mouseAbsolute, 32768, 32768, 0, [UIntPtr]::Zero)
        [CyranoTestDesktop]::mouse_event($mouseLeftDown, 0, 0, 0, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 300
        [CyranoTestDesktop]::mouse_event($mouseLeftUp, 0, 0, 0, [UIntPtr]::Zero)
    }
    'HasWindow' {
        if (-not [CyranoTestDesktop]::HasVisibleWindow($arguments[0], 0)) {
            exit 1
        }
    }
    'ProcessHasWindow' {
        if (-not [CyranoTestDesktop]::HasVisibleWindow($null, [uint32]$arguments[0])) {
            exit 1
        }
    }
    'KnownFolders' {
        [Environment]::GetFolderPath('LocalApplicationData', 'DoNotVerify')
        [Environment]::GetFolderPath('Programs', 'DoNotVerify')
    }
    'Processes' {
        Get-CimInstance Win32_Process -Filter (ExecutablePathFilter $arguments[0]) |
            ForEach-Object { "$($_.ProcessId) $($_.CommandLine)" }
    }
    'StopProcesses' {
        Get-CimInstance Win32_Process -Filter (ExecutablePathFilter $arguments[0]) |
            ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    }
    'RegistryString' {
        $key = Get-Item -LiteralPath "HKCU:\$($arguments[0])" -ErrorAction SilentlyContinue
        if ($key -and $key.GetValueNames() -contains $arguments[1]) {
            "$($key.GetValueKind($arguments[1])) $($key.GetValue($arguments[1]))"
        }
    }
    'HasRegistryKey' {
        if (-not (Test-Path -LiteralPath "HKCU:\$($arguments[0])")) {
            exit 1
        }
    }
    'Screenshot' {
        [CyranoTestDesktop]::SaveScreenshot([System.IO.Path]::GetFullPath($arguments[0]))
    }
    default {
        throw "desktop.ps1: no action $action"
    }
}
