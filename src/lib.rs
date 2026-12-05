use android_activity::AndroidApp;
use log::{info, LevelFilter};

#[no_mangle]
pub fn android_main(_app: AndroidApp) {
    // Inicializa la redirección de logs hacia Android logcat con etiqueta dedicada
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(LevelFilter::Info)
            .with_tag("RustAndroidDemo"),
    );

    info!("=== INICIANDO RUST EN ANDROID ===");

    // ==========================================
    // 1. CONDICIONALES
    // ==========================================
    let temperatura = 22;

    if temperatura > 30 {
        info!("Hace calor ({} °C).", temperatura);
    } else if temperatura >= 18 {
        info!("Clima templado ({} °C).", temperatura);
    } else {
        info!("Hace frío ({} °C).", temperatura);
    }

    // if como expresión
    let estado = if temperatura >= 20 { "agradable" } else { "fresco" };
    info!("Estado del día: {}", estado);

    // match exhaustivo
    let codigo_error = 404;
    let mensaje = match codigo_error {
        200 => "OK",
        400..=403 => "Error de cliente o permisos",
        404 => "No encontrado",
        500..=599 => "Error interno del servidor",
        _ => "Código desconocido",
    };
    info!("HTTP {}: {}", codigo_error, mensaje);

    // if let
    let coordenada: Option<i32> = Some(150);
    if let Some(valor) = coordenada {
        info!("Coordenada detectada: {}", valor);
    }

    // ==========================================
    // 2. BUCLES
    // ==========================================

    // loop con valor de retorno
    let mut contador = 0;
    let resultado = loop {
        contador += 1;
        if contador == 5 {
            break contador * 10;
        }
    };
    info!("Resultado devuelto por `loop`: {}", resultado);

    // while
    let mut combustible = 3;
    while combustible > 0 {
        info!("Nivel de combustible: {}", combustible);
        combustible -= 1;
    }
    info!("Tanque vacío.");

    // for con rango e iteración inversa
    for i in (1..=3).rev() {
        info!("Cuenta regresiva: {}", i);
    }
    info!("¡Despegue!");

    // for sobre arreglo con .enumerate()
    let estaciones = ["Otoño", "Invierno", "Primavera", "Verano"];
    for (indice, &estacion) in estaciones.iter().enumerate() {
        info!("Estación {}: {}", indice + 1, estacion);
    }

    // while let
    let mut pila = vec![10, 20, 30];
    while let Some(elemento) = pila.pop() {
        info!("Desapilando elemento: {}", elemento);
    }

    // Etiquetas de bucle ('label)
    'exterior: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 4 {
                info!("Condición cumplida ({}x{}=4), rompiendo bucle exterior.", i, j);
                break 'exterior;
            }
        }
    }

    info!("=== EJECUCIÓN FINALIZADA ===");
}
