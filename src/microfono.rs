use esp_idf_hal::i2s::{
    config::{DataBitWidth, StdConfig},
    I2sDriver,
    I2sRx,
};

pub fn configurar_i2s() -> StdConfig {
    StdConfig::philips(16_000, DataBitWidth::Bits32)
}

pub struct Microfono<'a> {
    i2s: I2sDriver<'a, I2sRx>,
}

impl<'a> Microfono<'a> {
    pub fn new(mut i2s: I2sDriver<'a, I2sRx>) -> anyhow::Result<Self> {
        i2s.rx_enable()?;

        Ok(Self { i2s })
    }

    pub fn leer(&mut self, buffer: &mut [u8]) -> anyhow::Result<usize> {
        let bytes_leidos = self.i2s.read(buffer, esp_idf_hal::delay::BLOCK)?;

        Ok(bytes_leidos)
    }
}