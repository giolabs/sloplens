# Install the sloplens release binary on Windows.
#
#   irm https://raw.githubusercontent.com/giolabs/sloplens/main/install.ps1 | iex
#
# SLOPLENS_VERSION      release tag to install, e.g. v0.2.0 (default: latest)
# SLOPLENS_INSTALL_DIR  target directory (default: %LOCALAPPDATA%\Programs\sloplens)

# Edits the registry value directly: [Environment]::GetEnvironmentVariable expands
# entries such as %USERPROFILE%, and writing them back would make that permanent.
function Add-ToUserPath([string]$Dir) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    try {
        $current = $key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $entries = @($current -split ';' | Where-Object { $_ })
        if ($entries -contains $Dir) { return }
        $key.SetValue('Path', (($entries + $Dir) -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)
    } finally {
        $key.Dispose()
    }
    # Clearing a variable that does not exist broadcasts the change to new terminals.
    [Environment]::SetEnvironmentVariable('SLOPLENS_PATH_REFRESH', $null, 'User')
    Write-Host "Added $Dir to your user PATH. Open a new terminal to use sloplens everywhere."
}

function Install-Sloplens {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    if (-not [Environment]::Is64BitOperatingSystem) {
        throw 'sloplens install: there is no prebuilt binary for 32-bit Windows; build from source with cargo'
    }
    $name = 'sloplens-x86_64-pc-windows-msvc'
    $version = if ($env:SLOPLENS_VERSION) { $env:SLOPLENS_VERSION } else { 'latest' }
    $dir = if ($env:SLOPLENS_INSTALL_DIR) { $env:SLOPLENS_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\sloplens' }
    $releases = 'https://github.com/giolabs/sloplens/releases'
    $url = if ($version -eq 'latest') { "$releases/latest/download/$name.zip" } else { "$releases/download/$version/$name.zip" }

    $tmp = Join-Path ([IO.Path]::GetTempPath()) "sloplens-$([Guid]::NewGuid())"
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
        Write-Host "Downloading sloplens ($version, x86_64-pc-windows-msvc)"
        $zip = Join-Path $tmp 'sloplens.zip'
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $zip
        Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$zip.sha256"
        $expected = ((Get-Content -Raw "$zip.sha256") -split '\s+')[0]
        $actual = (Get-FileHash -Algorithm SHA256 $zip).Hash
        if ($expected -ne $actual) {
            throw "sloplens install: checksum mismatch: expected $expected, got $actual"
        }

        Expand-Archive -Path $zip -DestinationPath $tmp
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
        $exe = Join-Path $dir 'sloplens.exe'
        Copy-Item -Force (Join-Path $tmp "$name\sloplens.exe") $exe
    } finally {
        Remove-Item -Recurse -Force $tmp
    }

    $installed = & $exe --version
    if ($LASTEXITCODE -ne 0) { throw "sloplens install: $exe was installed but does not run on this system" }
    Write-Host "Installed $installed to $exe"
    Add-ToUserPath $dir
    if (($env:Path -split ';') -notcontains $dir) { $env:Path = "$env:Path;$dir" }
}

Install-Sloplens
