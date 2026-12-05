# Rust Android Demo (Condicionales y Bucles)

Proyecto en Rust configurado para compilar y firmar un APK ARM64 automáticamente en GitHub Actions.

## Estructura del repositorio

```text
.
├── Cargo.toml
├── .gitignore
├── README.md
├── src/
│   └── lib.rs
└── .github/
    └── workflows/
        └── build-apk.yml
```

## Cómo obtener el APK

1. Sube estos archivos a la rama `main` de tu repositorio en GitHub.
2. Abre la pestaña **Actions** y espera a que termine el job **Build Rust Android APK**.
3. Descarga el artefacto `rust-android-demo-apk` en la sección **Artifacts**.

## Ver la salida en Android

```bash
adb install rust_android_demo.apk
adb logcat -s RustAndroidDemo:I
```
