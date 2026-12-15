$env:CARGO_TARGET_DIR = "C:\esp-target"
$env:WIFI_SSID = Read-Host "Nombre de la red Wi-Fi"
$env:WIFI_PASSWORD = Read-Host "Contraseña Wi-Fi"

cargo build