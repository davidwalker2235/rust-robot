$env:CARGO_TARGET_DIR = "C:\esp-target"
. "$PSScriptRoot\wifi.local.ps1"

cargo espflash flash --release --port COM7 --monitor