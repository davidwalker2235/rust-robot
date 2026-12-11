use esp_idf_svc::{
    eventloop::EspSystemEventLoop,
    nvs::EspDefaultNvsPartition,
    wifi::{BlockingWifi, ClientConfiguration, Configuration, EspWifi},
};

const WIFI_SSID: &str = env!("WIFI_SSID");
const WIFI_PASSWORD: &str = env!("WIFI_PASSWORD");

pub fn conectar_wifi(
    modem: esp_idf_hal::modem::Modem<'static>
) -> anyhow::Result<BlockingWifi<EspWifi<'static>>> {
    let eventos = EspSystemEventLoop::take()?;
    let almacenamiento = EspDefaultNvsPartition::take()?;

    let controlador = EspWifi::new(
        modem,
        eventos.clone(),
        Some(almacenamiento),
    )?;

    let mut wifi =  BlockingWifi::wrap(controlador, eventos)?;

    let configuracion = Configuration::Client(ClientConfiguration {
        ssid: WIFI_SSID
            .try_into()
            .map_err(|_| anyhow::anyhow!("El nombre de la red es demasiado largo"))?,
        password: WIFI_PASSWORD
            .try_into()
            .map_err(|_| anyhow::anyhow!("La contraseña es demasiado larga"))?,
        ..Default::default()
    });

    wifi.set_configuration(&configuracion)?;

    wifi.start()?;
    wifi.connect()?;
    wifi.wait_netif_up()?;

    let ip = wifi.wifi().sta_netif().get_ip_info()?.ip;
    log::info!("ESP32 conectada. Dirección IP: {}", ip);

    Ok(wifi)
}