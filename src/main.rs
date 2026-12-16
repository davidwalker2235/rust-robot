mod display;
mod servidor;
mod wifi;

use esp_idf_hal::{
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    units::Hertz,
};
use esp_idf_svc::{log::EspLogger, sys};

fn main() -> anyhow::Result<()> {
    // Aplica los parches necesarios para el entorno ESP-IDF.
    sys::link_patches();

    // Configura los mensajes de registro de ESP-IDF.
    EspLogger::initialize_default();

    // Obtiene acceso a los periféricos de la ESP32.
    let peripherals = Peripherals::take()?;

    // Configura el bus I²C de la pantalla.
    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio21, // SDA
        peripherals.pins.gpio22, // SCL
        &I2cConfig::new().baudrate(Hertz(400_000)),
    )?;

    // Inicializa la pantalla una sola vez.
    let mut display = display::Display::new(i2c)?;

    // Muestra la bienvenida.
    display.write_display("Bienvenido!")?;

    // Conecta al Wi-Fi y mantiene activo el controlador.
    let _wifi = wifi::conectar_wifi(peripherals.modem)?;

    // Solicita y recibe el mensaje del servidor.
    let mensaje = servidor::saludar_servidor()?;

    // Sustituye la bienvenida por el mensaje recibido.
    display.write_display(&mensaje)?;

    // Mantiene el programa activo.
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}