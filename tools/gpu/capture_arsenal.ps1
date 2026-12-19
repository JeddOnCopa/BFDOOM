param([long]$Window, [string]$Destination)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ArsenalCapture {
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr window, out Rect bounds);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window, ref Point point);
}
'@
$bounds = [ArsenalCapture+Rect]::new()
$origin = [ArsenalCapture+Point]::new()
if (![ArsenalCapture]::GetClientRect([IntPtr]$Window, [ref]$bounds) -or
    ![ArsenalCapture]::ClientToScreen([IntPtr]$Window, [ref]$origin)) {
    throw 'Could not resolve the client rectangle'
}
$image = [Drawing.Bitmap]::new($bounds.R, $bounds.B)
try {
    $graphics = [Drawing.Graphics]::FromImage($image)
    try {
        $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, $image.Size)
        $image.Save($Destination, [Drawing.Imaging.ImageFormat]::Png)
    } finally { $graphics.Dispose() }
} finally { $image.Dispose() }
