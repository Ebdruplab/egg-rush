param([string] $Source, [string] $Destination)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$hen = [Drawing.Image]::FromFile((Join-Path $Source 'clothing-kit\hen-48x44.png'))

function New-SetupImage([string] $name, [int] $width, [int] $height) {
    $canvas = [Drawing.Bitmap]::new($width, $height)
    $brush = [Drawing.Graphics]::FromImage($canvas)
    $brush.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $brush.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
    try {
        if ($name -eq 'hen.ico') {
            $brush.DrawImage($hen, 0, 4, 96, 88)
            $png = [IO.MemoryStream]::new()
            $canvas.Save($png, [Drawing.Imaging.ImageFormat]::Png)
            $file = [IO.BinaryWriter]::new([IO.File]::Create((Join-Path $Destination $name)))
            try {
                # One 32-bit RGBA image with a PNG payload in an ICO directory.
                $file.Write([byte[]](0,0,1,0,1,0,96,96,0,0,1,0,32,0))
                $file.Write([int]$png.Length)
                $file.Write([int]22)
                $file.Write($png.ToArray())
            } finally { $file.Dispose(); $png.Dispose() }
            return
        }
        $brush.Clear([Drawing.Color]::White)
        if ($name -eq 'banner.bmp') {
            $brush.DrawImage($hen, 434, 7, 48, 44)
        } else {
            # Keep the right side white for the native setup dialog text.
            $brush.FillRectangle([Drawing.Brushes]::MidnightBlue, 0, 0, 157, $height)
            $brush.FillRectangle([Drawing.Brushes]::Goldenrod, 157, 0, 3, $height)
            foreach ($star in @(@(23,48), @(102,22), @(120,88), @(50,76), @(33,234), @(104,266), @(130,220))) {
                $brush.FillRectangle([Drawing.Brushes]::Gold, $star[0]-5, $star[1]-1, 13, 3)
                $brush.FillRectangle([Drawing.Brushes]::Gold, $star[0], $star[1]-6, 3, 13)
            }
            $brush.DrawImage($hen, 4, 87, 144, 132)
        }
        $canvas.Save((Join-Path $Destination $name), [Drawing.Imaging.ImageFormat]::Bmp)
    } finally { $brush.Dispose(); $canvas.Dispose() }
}
try {
    New-SetupImage 'hen.ico' 96 96
    New-SetupImage 'banner.bmp' 493 58
    New-SetupImage 'dialog.bmp' 493 312
} finally { $hen.Dispose() }
