mod wifi;
use esp_idf_svc::{sys, log::EspLogger};
use esp_idf_hal::{
    delay::FreeRtos,
    gpio::PinDriver,
    peripherals::Peripherals,
};

fn main() -> anyhow::Result<()>{
    sys::link_patches();
    EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;
    let _wifi = wifi::conectar_wifi(peripherals.modem);
    let mut led = PinDriver::output(peripherals.pins.gpio2)?;
    led.set_low()?;
    let mut buffer = [0u8, 1];

    sys::esp!(unsafe {
        sys::uart_driver_install(
            sys::uart_port_t_UART_NUM_0,
            256,
            0,
            0,
            std::ptr::null_mut(),
            0,
        )
    })?;

    loop {
        let bytes_leidos = unsafe {
            sys::uart_read_bytes(
                sys::uart_port_t_UART_NUM_0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                0,
            )
        };
        if bytes_leidos == 1 {
            match buffer[0] {
                b'1' => led.set_high()?,
                b'0' => led.set_low()?,
                _ => {}
            }
        }
        FreeRtos::delay_ms(100);
    }
}
