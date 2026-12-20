$ErrorActionPreference = 'Stop'
$runtime = Join-Path $PSScriptRoot 'runtime'
New-Item -ItemType Directory -Force -Path $runtime | Out-Null

function Get-VerifiedAsset([string]$Name, [string]$Url, [string]$Sha256) {
    $file = Join-Path $runtime $Name
    if (Test-Path -LiteralPath $file) {
        if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -eq $Sha256) {
            Write-Host "Verified $Name"
            return
        }
        throw "Different file found at $file. Move it aside before retrying."
    }
    $part = "$file.part"
    curl.exe -fL --retry 3 --output $part $Url
    if ($LASTEXITCODE -ne 0) { throw "Could not download $Name" }
    if ((Get-FileHash -LiteralPath $part -Algorithm SHA256).Hash -ne $Sha256) {
        throw "Checksum mismatch for $Name"
    }
    Move-Item -LiteralPath $part -Destination $file
}
Get-VerifiedAsset 'qwen.gguf' 'https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf' '6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e'
Get-VerifiedAsset 'llama.zip' 'https://github.com/ggml-org/llama.cpp/releases/download/b13368/llama-b13368-bin-win-cpu-x64.zip' '6ddc1b22f4d41c191097cb1474e6ccc64d76f006c2b178cb04c61e64cddc103f'
$destination = Join-Path $runtime 'llama'
if (-not (Test-Path -LiteralPath (Join-Path $destination 'llama-server.exe'))) {
    Expand-Archive -LiteralPath (Join-Path $runtime 'llama.zip') -DestinationPath $destination
}
Write-Host 'Local runtime ready.'
