param(
    [ValidateSet('x86_64-pc-windows-msvc', 'x86_64-pc-windows-gnu')]
    [string] $Platform = 'x86_64-pc-windows-msvc',
    [string] $Version = $env:EGG_RUSH_VERSION,
    [string] $ProjectRoot = (Get-Item -LiteralPath $PSScriptRoot).Parent.FullName
)
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $ProjectRoot).FullName
$work = Join-Path $root 'target\msi'
$tools = $work
if ($root.StartsWith('\\')) {
    # WiX loads embedded resources from local .NET assemblies.
    $tools = Join-Path ([IO.Path]::GetTempPath()) 'EggRush-WiX-5.0.2'
}
$exe = Join-Path $root "dist\$Platform\egg-rush.exe"
$output = Join-Path $root 'dist\EggRush-windows-x64.msi'
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Missing $exe. Run build.sh --msi first." }
New-Item -ItemType Directory -Force -Path $work | Out-Null

# Local builds follow Cargo. Tagged releases use the three numeric MSI fields.
if (-not $Version) {
    $manifest = Get-Content -Raw -LiteralPath (Join-Path $root 'Cargo.toml')
    $Version = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
}
if ($Version -notmatch '^v?(\d+)\.(\d+)\.(\d+)(?:[-+][0-9a-zA-Z.+-]+)?$' -or
    [long]$Matches[1] -gt 255 -or [long]$Matches[2] -gt 255 -or [long]$Matches[3] -gt 65535) {
    throw "Invalid Windows Installer version '$Version'. Expected major.minor.patch."
}
$Version = '{0}.{1}.{2}' -f $Matches[1], $Matches[2], $Matches[3]

# Use the .NET Framework WiX CLI from the pinned SDK without a global install.
Add-Type -AssemblyName System.IO.Compression.FileSystem
function Get-WixPackage([string] $name, [string] $digest, [string] $entry) {
    $package = "$name.5.0.2"
    $archive = Join-Path $work "$package.nupkg"
    $folder = Join-Path $tools $package
    if (-not (Test-Path -LiteralPath $archive)) {
        $uri = "https://api.nuget.org/v3-flatcontainer/$name/5.0.2/$package.nupkg"
        Invoke-WebRequest -UseBasicParsing -Uri $uri -OutFile "$archive.partial"
        Move-Item -LiteralPath "$archive.partial" -Destination $archive
    }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $digest) {
        throw "Unexpected checksum for $archive. Check the download before rebuilding."
    }
    if (-not (Test-Path -LiteralPath $folder)) {
        [IO.Compression.ZipFile]::ExtractToDirectory($archive, $folder)
    }
    return (Get-Item -LiteralPath (Join-Path $folder $entry)).FullName
}
$wix = Get-WixPackage 'wixtoolset.sdk' 'e0f1f6003babb38772e5791b0f41705dd324c74dced9da5f6e67d20a411867d8' 'tools\net472\x64\wix.exe'
$ui = Get-WixPackage 'wixtoolset.ui.wixext' '5ef2c707614b9f70b6bbadd2d4abcb4124efee215e9b16bfbc80113079a604c7' 'wixext5\WixToolset.UI.wixext.dll'

# Package only the game's catalogs, never a previously played dist folder.
function Write-FileList([string] $directory, [string[]] $extensions) {
    $files = Get-ChildItem -LiteralPath (Join-Path $root $directory) -File |
        Where-Object { $extensions -contains $_.Extension } | Sort-Object Name
    if (-not $files) { throw "No game data in $directory." }
    $lines = foreach ($file in $files) {
        if ($file.Length -eq 0) { throw "Empty game file $file." }
        $source = [Security.SecurityElement]::Escape("$directory\$($file.Name)")
        '  <File Source="{0}" />' -f $source
    }
    @('<Include xmlns="http://wixtoolset.org/schemas/v4/wxs">', $lines, '</Include>') |
        Set-Content -LiteralPath (Join-Path $work "$directory.wxi") -Encoding UTF8
}
Write-FileList 'clothes' @('.pix')
Write-FileList 'clothing-kit' @('.pix', '.md', '.png')
Write-FileList 'fonts' @('.txt')

& (Join-Path $PSScriptRoot 'artwork.ps1') -Source $root -Destination $work
$license = Get-Content -Raw -LiteralPath (Join-Path $root 'LICENSE')
$rtf = $license.Replace('\', '\\').Replace('{', '\{').Replace('}', '\}') -replace '\r?\n', '\par '
Set-Content -LiteralPath (Join-Path $work 'license.rtf') -Encoding Ascii -Value ("{\rtf1\ansi\fs19 " + $rtf + "}")

$localMsi = Join-Path $tools ("EggRush-" + [guid]::NewGuid().ToString('N') + '.msi')
try {
    & $wix build (Join-Path $PSScriptRoot 'EggRush.wxs') -arch x64 -ext $ui -culture en-US -pdbtype none -i $work -b $root -b $work -d "Version=$Version" -d "Exe=$exe" -d "Art=$work" -o $localMsi
    if ($LASTEXITCODE -ne 0) { throw "WiX build failed ($LASTEXITCODE)." }
    Copy-Item -LiteralPath $localMsi -Destination $output -Force
} finally {
    if (Test-Path -LiteralPath $localMsi) { Remove-Item -LiteralPath $localMsi }
}
Write-Host "Egg Rush $Version installer ready in $output"
