mod display;
mod servidor;
mod wifi;
mod microfono;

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

    let configuracion = microfono::configurar_i2s();

    let i2s = esp_idf_hal::i2s::I2sDriver::<esp_idf_hal::i2s::I2sRx>::new_std_rx(
        peripherals.i2s0,
        &configuracion,
        peripherals.pins.gpio26,                 // SCK: reloj
        peripherals.pins.gpio33,                 // SD: datos
        esp_idf_hal::gpio::AnyIOPin::none(),     // MCLK: no se utiliza
        peripherals.pins.gpio25,                 // WS: selección de canal
    )?;

    let mut microfono = microfono::Microfono::new(i2s)?;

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

    let mut buffer = [0u8; 256];

    loop {
        let mut total_bytes = 0;
        let mut distintos_de_cero = 0;

        for _ in 0..250 {
            let bytes_leidos = microfono.leer(&mut buffer)?;

            total_bytes += bytes_leidos;
            distintos_de_cero += buffer[..bytes_leidos]
                .iter()
                .filter(|&&byte| byte != 0)
                .count();
        }

        log::info!(
            "Bytes leídos: {}. Distintos de cero: {}",
            total_bytes,
            distintos_de_cero
        );
    }
}