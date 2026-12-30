[CmdletBinding()]
param(
    [switch]$Force
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

# Windows PowerShell 5.1 may otherwise negotiate an older TLS protocol.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$repoRoot = Split-Path -Parent $PSScriptRoot
$modelDirectory = Join-Path $repoRoot "models"
New-Item -ItemType Directory -Path $modelDirectory -Force | Out-Null

function Expand-GzipFile {
    param(
        [Parameter(Mandatory = $true)][string]$SourcePath,
        [Parameter(Mandatory = $true)][string]$DestinationPath
    )

    $source = $null
    $target = $null
    $gzip = $null

    try {
        $source = [System.IO.File]::OpenRead($SourcePath)
        $target = [System.IO.File]::Create($DestinationPath)
        $gzip = [System.IO.Compression.GzipStream]::new($source, [System.IO.Compression.CompressionMode]::Decompress)
        $gzip.CopyTo($target)
    }
    finally {
        if ($gzip) { $gzip.Dispose() }
        if ($target) { $target.Dispose() }
        if ($source) { $source.Dispose() }
    }

    if (-not (Test-Path $DestinationPath) -or (Get-Item $DestinationPath).Length -eq 0) {
        throw "The extracted file is missing or empty: $DestinationPath"
    }
}

function Get-TinyAsrAsset {
    param(
        [Parameter(Mandatory = $true)][string]$FileName,
        [Parameter(Mandatory = $true)][string]$Url
    )

    $destination = Join-Path $modelDirectory $FileName
    $archive = "$destination.download"
    $temporaryOutput = "$destination.extracting"

    if ((Test-Path $destination) -and -not $Force) {
        Write-Host "Already present: $FileName"
        return
    }

    try {
        Write-Host "Downloading $FileName ..."
        Invoke-WebRequest -Uri $Url -OutFile $archive -UseBasicParsing

        if (-not (Test-Path $archive) -or (Get-Item $archive).Length -lt 1000) {
            throw "The downloaded archive is unexpectedly small: $FileName"
        }

        Write-Host "Extracting $FileName ..."
        Expand-GzipFile -SourcePath $archive -DestinationPath $temporaryOutput
        Move-Item -Path $temporaryOutput -Destination $destination -Force
        Write-Host ("Ready: {0} ({1:N1} MiB)" -f $FileName, ((Get-Item $destination).Length / 1MB))
    }
    finally {
        Remove-Item -Path $archive, $temporaryOutput -Force -ErrorAction SilentlyContinue
    }
}

$baseUrl = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models"

Get-TinyAsrAsset -FileName "en-fa.tzf" -Url "$baseUrl/en-fa.tzf.gz?download=true"
Get-TinyAsrAsset -FileName "silero_vad.onnx" -Url "$baseUrl/silero_vad.onnx.gz?download=true"

Write-Host ""
Write-Host "TinyASR model setup completed."
Write-Host "Model directory: $modelDirectory"
