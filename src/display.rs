use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};
use esp_idf_hal::i2c::I2cDriver;
use ssd1306::{
    mode::BufferedGraphicsMode,
    prelude::*,
    I2CDisplayInterface,
    Ssd1306,
};

// Tipo concreto del controlador de nuestra pantalla.
type Controlador<'a> = Ssd1306<
    I2CInterface<I2cDriver<'a>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
>;

pub struct Display<'a> {
    pantalla: Controlador<'a>,
}

impl<'a> Display<'a> {
    // Crea e inicializa la pantalla una sola vez.
    pub fn new(i2c: I2cDriver<'a>) -> anyhow::Result<Self> {
        let interface = I2CDisplayInterface::new_custom_address(i2c, 0x3C);

        let mut pantalla = Ssd1306::new(
            interface,
            DisplaySize128x64,
            DisplayRotation::Rotate0,
        )
        .into_buffered_graphics_mode();

        pantalla
            .init()
            .map_err(|error| anyhow::anyhow!("Error al iniciar la pantalla: {:?}", error))?;

        Ok(Self { pantalla })
    }

    // Cambia el texto de la pantalla ya inicializada.
    pub fn write_display(&mut self, text: &str) -> anyhow::Result<()> {
        self.pantalla.clear_buffer();

        let estilo = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
        let caracteres: Vec<char> = text.chars().collect();

        for (numero_linea, fragmento) in caracteres.chunks(21).take(6).enumerate() {
            let linea: String = fragmento.iter().collect();
            let posicion_vertical = 10 + numero_linea as i32 * 10;

            Text::new(&linea, Point::new(0, posicion_vertical), estilo)
                .draw(&mut self.pantalla)
                .map_err(|error| anyhow::anyhow!("Error al dibujar el texto: {:?}", error))?;
        }

        self.pantalla
            .flush()
            .map_err(|error| anyhow::anyhow!("Error al actualizar la pantalla: {:?}", error))?;

        Ok(())
    }
}