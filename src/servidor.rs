use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub fn saludar_servidor() -> anyhow::Result<String> {
    // Conecta con el servidor de casa.
    let mut conexion = TcpStream::connect("192.168.68.78:18080")?;

    // Evita esperar indefinidamente una respuesta.
    conexion.set_read_timeout(Some(Duration::from_secs(5)))?;
    conexion.set_write_timeout(Some(Duration::from_secs(5)))?;

    // Envía una petición HTTP al servidor.
    let peticion = "GET / HTTP/1.1\r\n\
                    Host: 192.168.68.78:18080\r\n\
                    Connection: close\r\n\
                    \r\n";

    conexion.write_all(peticion.as_bytes())?;

    // Lee la respuesta hasta que el servidor cierre la conexión.
    let mut respuesta = String::new();
    conexion.read_to_string(&mut respuesta)?;

    log::info!("Respuesta del servidor:\n{}", respuesta);

    let (_, mensaje) = respuesta.split_once("\r\n\r\n").ok_or_else(|| anyhow::anyhow!("La respuesta HTTP no tiene cuerpo"))?;

    Ok(mensaje.to_owned())
}