# Geomicología ML para Android
Proyecto Android nativo Java + motor Rust JNI (SmartCore). Sin Python ni OpenCV externo. Android 8+ (API 26). No requiere internet en ejecución.

## Compilar en Windows
Instalar Android Studio, SDK 35, NDK (por SDK Manager), JDK 17 y Rust desde rustup.rs. Instalar Gradle 8.9 o usar Android Studio para sincronizar el proyecto. En PowerShell, definir ANDROID_NDK_HOME con la ruta real del NDK instalado y JAVA_HOME con el JDK 17. Desde la carpeta del proyecto:

```powershell
cargo install cargo-ndk --locked
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cd rust
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -p 26 -o ../app/src/main/jniLibs build --release
cd ..
gradle :app:assembleDebug
```

APK: app/build/outputs/apk/debug/app-debug.apk. Alternativamente usar Build APK(s) de Android Studio después de compilar Rust. Transferir APK al teléfono y autorizar instalación desde esa fuente.

## Uso
Abrir foto; seleccionar tratamiento; marcar cristales y fondo; opcionalmente marcar vértices de hifa (sin polígono se usa toda la imagen). Deslizador ajusta pincel. Pellizcar para zoom; botón Mover permite arrastrar con un dedo. Segmentar; alternar vista; elegir Carpeta antes de guardar para exportar PNG, CSV y XLSX acumulativos. Los archivos internos se conservan entre sesiones, pero se eliminan al desinstalar. Exportar a carpeta externa para respaldo. Android puede añadir sufijos a exportaciones repetidas. No importa Excel previo. TIFF no está garantizado por el decodificador Android; convertir a PNG si falla.

## Validación
No se ha compilado ni probado en Android en este entorno. El motor reproduce los diez tipos de descriptores con LAB y filtros propios en coma flotante, bordes replicados y muestreo determinista, no idénticos a OpenCV/scikit-learn. Comparar con imágenes de referencia antes de usar para resultados científicos. No incluye halos amarillos ni texto incrustado en PNG. El porcentaje se muestra en pantalla y tablas. La interfaz usa Java, el cálculo ML Rust. El APK no está incluido.
