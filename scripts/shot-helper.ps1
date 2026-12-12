Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$b = [System.Windows.Forms.SystemInformation]::VirtualScreen
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($b.X, $b.Y, 0, 0, $bmp.Size)
$bmp.Save('C:\StudentGuard-test\shot.png', [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
('SESSION=' + [System.Diagnostics.Process]::GetCurrentProcess().SessionId + ' SCREEN=' + $b.Width + 'x' + $b.Height) | Set-Content 'C:\StudentGuard-test\shot.txt'
