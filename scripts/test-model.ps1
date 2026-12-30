[CmdletBinding()]
param(
    [string]$AsrModelPath = "models/fa.tzf",
    [string]$VadModelPath = "models/silero_vad.onnx"
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    if (-not (Test-Path $AsrModelPath -PathType Leaf)) {
        throw "Persian ASR model not found: $AsrModelPath. Run .\scripts\download-models.ps1 first."
    }
    if (-not (Test-Path $VadModelPath -PathType Leaf)) {
        throw "Silero VAD model not found: $VadModelPath. Run .\scripts\download-models.ps1 first."
    }

    cargo run --release -p ab_voice_asr --example model_smoke_test -- $AsrModelPath $VadModelPath
    if ($LASTEXITCODE -ne 0) {
        throw "Persian TinyASR model smoke test failed with exit code $LASTEXITCODE."
    }
}
finally {
    Pop-Location
}
