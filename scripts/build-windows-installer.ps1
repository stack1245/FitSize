[CmdletBinding()]
param(
    [ValidateSet('x64', 'arm64', 'all')]
    [string]$Arch = 'x64',
    [switch]$SkipBuild,
    [string]$OutputDir = "$PSScriptRoot/../artifacts/windows"
)

$ErrorActionPreference = 'Stop'

function Find-InnoCompiler {
    $command = Get-Command ISCC.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($command) { return $command.Source }
    foreach ($base in @(${env:ProgramFiles(x86)}, $env:ProgramFiles, "$env:LOCALAPPDATA/Programs", $env:LOCALAPPDATA)) {
        if (!$base) { continue }
        $path = Join-Path $base 'Inno Setup 6/ISCC.exe'
        if (Test-Path -LiteralPath $path -PathType Leaf) { return $path }
    }
    throw 'Install Inno Setup 6 or add ISCC.exe to PATH.'
}

function Assert-AppArchitecture([string]$Path, [string]$Platform) {
    $expected = if ($Platform -eq 'arm64') { 0xAA64 } else { 0x8664 }
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw "Missing MZ header in $Path" }
        $reader.BaseStream.Position = 0x3C
        $offset = $reader.ReadUInt32()
        $reader.BaseStream.Position = $offset
        if ($reader.ReadUInt32() -ne 0x4550) { throw "Invalid PE signature in $Path" }
        if ($reader.ReadUInt16() -ne $expected) { throw "Expected $Platform executable at $Path" }
    } finally {
        $reader.Dispose()
    }
}

$compiler = Find-InnoCompiler
$OutputDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDir)
$targets = [ordered]@{ x64 = 'x86_64-pc-windows-msvc'; arm64 = 'aarch64-pc-windows-msvc' }
Push-Location "$PSScriptRoot/.."
try {
    $version = (Get-Content src-tauri/tauri.conf.json -Raw -Encoding UTF8 | ConvertFrom-Json).version
    if (!$version) { throw 'Missing Tauri app version' }
    [void][IO.Directory]::CreateDirectory($OutputDir)
    $checksums = foreach ($platform in $targets.Keys) {
        if ($Arch -ne 'all' -and $Arch -ne $platform) { continue }
        $target = $targets[$platform]
        $source = "src-tauri/target/$target/release/fitsize.exe"
        if (!$SkipBuild) {
            & pnpm exec tauri build --target $target --no-bundle | Out-Host
            if ($LASTEXITCODE -ne 0) { throw "Tauri build failed for $platform" }
        } elseif ($platform -eq 'x64' -and !(Test-Path -LiteralPath $source)) {
            $source = 'src-tauri/target/release/fitsize.exe'
        }
        $source = (Get-Item -LiteralPath $source).FullName
        Assert-AppArchitecture $source $platform

        & $compiler "/DAppVersion=$version" "/DAppArch=$platform" "/DSourceExe=$source" "/DOutputDir=$OutputDir" 'installer/windows/FitSize.iss' | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed for $platform" }
        $name = "FitSize-${version}-windows-${platform}-setup.exe"
        $installer = Get-Item -LiteralPath (Join-Path $OutputDir $name)
        if (!$installer.Length) { throw "Empty installer $name" }
        $hash = Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256
        "$($hash.Hash.ToLowerInvariant())  $name"
    }
    Set-Content -LiteralPath (Join-Path $OutputDir 'SHA256SUMS.txt') -Value $checksums -Encoding ASCII
} finally {
    Pop-Location
}
