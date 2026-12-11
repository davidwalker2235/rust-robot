mod servidor;
mod wifi;

use esp_idf_hal::peripherals::Peripherals;
use esp_idf_svc::{log::EspLogger, sys};

fn main() -> anyhow::Result<()> {
    sys::link_patches();
    EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;

    // Conecta al Wi-Fi y mantiene activo el controlador.
    let _wifi = wifi::conectar_wifi(peripherals.modem)?;

    // Envía una petición HTTP al servidor.
    servidor::saludar_servidor()?;

    // Mantiene el programa activo.
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}