mod servidor;
mod wifi;

use esp_idf_hal::peripherals::Peripherals;
use esp_idf_svc::{log::EspLogger, sys};
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use esp_idf_hal::units::Hertz;

fn main() -> anyhow::Result<()> {
    sys::link_patches();
    EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;

    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio21, // SDA
        peripherals.pins.gpio22, // SCL
        &I2cConfig::new().baudrate(Hertz(400_000)),
    )?;

    let interface = I2CDisplayInterface::new_custom_address(i2c, 0x3C);

    let mut pantalla = Ssd1306::new(
        interface,
        DisplaySize128x64,
        DisplayRotation::Rotate0,
    ).into_buffered_graphics_mode();

    pantalla
        .init()
        .map_err(|error| anyhow::anyhow!("Error al iniciar la pantalla: {:?}", error))?;

    let estilo = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    Text::new("Hola, David!", Point::new(0, 15), estilo)
        .draw(&mut pantalla)
        .map_err(|error| anyhow::anyhow!("Error al dibujar el texto: {:?}", error))?;

    pantalla
        .flush()
        .map_err(|error| anyhow::anyhow!("Error al actualizar la pantalla: {:?}", error))?;

    // Conecta al Wi-Fi y mantiene activo el controlador.
    let _wifi = wifi::conectar_wifi(peripherals.modem)?;

    // Envía una petición HTTP al servidor.
    let mensaje =servidor::saludar_servidor()?;

    pantalla.clear_buffer();

    let caracteres: Vec<char> = mensaje.chars().collect();

    for (numero_linea, fragmento) in caracteres.chunks(21).take(6).enumerate() {
        let linea: String = fragmento.iter().collect();
        let posicion_vertical = 10 + numero_linea as i32 * 10;

        Text::new(&linea, Point::new(0, posicion_vertical), estilo)
            .draw(&mut pantalla)
            .map_err(|error| anyhow::anyhow!("Error al dibujar el mensaje: {:?}", error))?;
    }

    pantalla
        .flush()
        .map_err(|error| anyhow::anyhow!("Error al actualizar la pantalla: {:?}", error))?;

    // Mantiene el programa activo.
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}