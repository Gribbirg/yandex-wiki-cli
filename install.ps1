#requires -Version 7.0
[CmdletBinding()]
param([ValidateNotNullOrEmpty()][string] $InstallHome = $HOME)

$ErrorActionPreference = 'Stop'
if (!$IsWindows) { throw 'Use sh ./install.sh on macOS and Linux' }
$isolated = $PSBoundParameters.ContainsKey('InstallHome')
$InstallHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($InstallHome)
$name = 'ywiki'
$bin = if ($isolated) { Join-Path $InstallHome '.local/bin' }
       else { Join-Path $env:LOCALAPPDATA "Programs/$name" }
$destination = Join-Path $bin "$name.exe"
$skills = foreach ($agent in '.agents', '.claude') {
    Join-Path $InstallHome "$agent/skills/$name"
}
$source = Join-Path $PSScriptRoot "skills/$name"
$executable = Join-Path $PSScriptRoot "$name.exe"

function Assert-Skill([string] $Directory) {
    $file = Join-Path $Directory 'SKILL.md'
    if (!(Test-Path -LiteralPath $file -PathType Leaf) -or
        !(Select-String -LiteralPath $file -Pattern "^name:\s+`"?$name`"?\s*$" -Quiet)) {
        throw "Missing or invalid skill in $Directory"
    }
}

function Get-SkillManifest([string] $Directory) {
    Get-ChildItem -LiteralPath $Directory -Recurse -Force | ForEach-Object {
        if ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Unexpected link at $($_.FullName)"
        }
        $relative = $_.FullName.Substring($Directory.Length)
        if ($_.PSIsContainer) { "$relative/" }
        else { "$relative=" + (Get-FileHash -LiteralPath $_.FullName).Hash }
    }
}

function Get-CliVersion([string] $Path) {
    $version = & $Path --version
    if ($LASTEXITCODE -ne 0 -or "$version" -notlike "$name *") { throw "Cannot verify $Path" }
    "$version"
}

function Add-PathEntry([string] $Value, [string] $Directory, [bool] $Expand) {
    foreach ($entry in $Value.Split(';')) {
        $candidate = if ($Expand) { [Environment]::ExpandEnvironmentVariables($entry) } else { $entry }
        if ($candidate.Trim().Trim('"').TrimEnd('\', '/') -eq $Directory) { return $Value }
    }
    if ($Value.Length -and !$Value.EndsWith(';')) { $Value += ';' }
    return $Value + $Directory
}

function Add-UserPath([string] $Directory) {
    # Preserve both the original registry type and unexpanded references such as %USERPROFILE%.
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    try {
        $raw = $key.GetValue('Path', $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $kind = if ($null -eq $raw) { [Microsoft.Win32.RegistryValueKind]::ExpandString }
                else { $key.GetValueKind('Path') }
        if ($kind -notin 'String', 'ExpandString') { throw 'Unexpected registry type for user Path' }
        $updated = Add-PathEntry $raw $Directory ($kind -eq 'ExpandString')
        if ($updated -ceq $raw) { return }
        if (!('CliInstaller.EnvironmentChange' -as [type])) {
            Add-Type -Namespace CliInstaller -Name EnvironmentChange -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
public static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint msg, UIntPtr wParam,
    string lParam, uint flags, uint timeout, out UIntPtr result);
'@
        }
        $key.SetValue('Path', $updated, $kind)
    } finally { $key.Dispose() }
    # Notify Explorer (WM_SETTINGCHANGE) so new terminals receive the updated environment.
    $result = [UIntPtr]::Zero
    [void][CliInstaller.EnvironmentChange]::SendMessageTimeout(
        [IntPtr]0xffff, 0x1a, [UIntPtr]::Zero, 'Environment', 2, 2000, [ref]$result)
}

if (!$isolated) {
    if ($bin.Contains(';')) { throw "Cannot add a directory containing a semicolon to PATH: $bin" }
    $existing = Get-Command -Name $name -ErrorAction SilentlyContinue
    if ($existing -and ($existing.CommandType -ne 'Application' -or $existing.Path -ne $destination)) {
        throw "The command '$name' already exists ($($existing.CommandType) $($existing.Source)). Resolve the conflict before installing."
    }
}
Assert-Skill $source
if (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'Cargo.toml')) {
    Push-Location -LiteralPath $PSScriptRoot
    try {
        cargo build --release --locked --bin $name --target-dir target
        if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed' }
    } finally { Pop-Location }
    $executable = Join-Path $PSScriptRoot "target/release/$name.exe"
}
$version = Get-CliVersion $executable
$manifest = @(Get-SkillManifest $source)
foreach ($directory in $skills) {
    if (Test-Path -LiteralPath $directory) {
        if (!(Test-Path -LiteralPath $directory -PathType Container) -or
            (Get-Item -LiteralPath $directory -Force).LinkType -or
            (Compare-Object $manifest @(Get-SkillManifest $directory) -CaseSensitive)) {
            throw "Back up and move $directory before installing"
        }
    }
}
if (Test-Path -LiteralPath $destination) {
    if (!(Test-Path -LiteralPath $destination -PathType Leaf) -or
        (Get-Item -LiteralPath $destination -Force).LinkType -or
        (Get-FileHash -LiteralPath $destination).Hash -ne (Get-FileHash -LiteralPath $executable).Hash) {
        throw "Back up and move $destination before installing"
    }
} else {
    [IO.Directory]::CreateDirectory($bin) | Out-Null
    [IO.File]::Copy($executable, $destination, $false)
}
foreach ($directory in $skills) {
    if (!(Test-Path -LiteralPath $directory)) {
        [IO.Directory]::CreateDirectory((Split-Path $directory)) | Out-Null
        Copy-Item -LiteralPath $source -Destination $directory -Recurse
    }
    Assert-Skill $directory
    if (Compare-Object $manifest @(Get-SkillManifest $directory) -CaseSensitive) {
        throw "Installed skill mismatch in $directory"
    }
}
if ((Get-CliVersion $destination) -ne $version) { throw 'Installed version mismatch' }
if (!$isolated) {
    Add-UserPath $bin
    $env:Path = Add-PathEntry $env:Path $bin $false
}
Write-Output "Installed $version at $destination with skills in $skills"
