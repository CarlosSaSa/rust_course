use std::time::Duration;
use tokio::time::sleep;

// async fn devuelve un Future<Output=String> no un String directamente
pub async fn descargar(id: u32) -> String {
    println!("Descargando: {id} ...");
    sleep(Duration::from_millis(200)).await; // SImula I/O
    format!("Datos-{id}")
}

// Un Future puede devolver un Result y usar el operador de ? como cualquier funcion
pub async fn procesar(id: u32) -> Result<usize, String> {
    let datos = descargar(id).await;
    if datos.is_empty() {
        return Err("vacio".into());
    }
    Ok(datos.len())
}
