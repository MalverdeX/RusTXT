# RusTXT — versión personalizada de MalverdeX

Esta versión es una adaptación personal de [RusTXT](https://github.com/tsubaie/RusTXT), el editor de texto plano creado por Talal A. Alsubaie. El proyecto original y sus colaboradores conservan sus respectivas atribuciones y licencias.

## Cambios principales

- Interfaz en español con una apariencia oscura y un icono personalizado.
- Preferencias de fuente, tamaño y colores del editor, sin añadir formato a los archivos de texto.
- Gestión de pestañas y recuperación de borradores cuando un archivo se mueve o elimina.
- Referencia de atajos para Windows/Linux y macOS.

## Windows

Descarga y descomprime el paquete portátil de la sección de versiones y ejecuta `rustxt-iced.exe`. El programa edita archivos de texto plano; no es necesario instalarlo para probarlo.

Para compilar desde el código fuente, instala Rust estable y las herramientas de compilación para Windows. Después ejecuta:

```powershell
cargo build --release --locked -p rustxt-iced
```

El ejecutable se genera en `target/release/rustxt-iced.exe`. Esta adaptación se ha probado en Windows; consulta la documentación original para otros sistemas.

## Licencias

El código original de RusTXT se distribuye bajo la licencia MIT incluida en [LICENSE](LICENSE). Los componentes de Iced conservan su licencia MIT; consulta [vendor/LICENSE-ICED](vendor/LICENSE-ICED) y las licencias de las demás dependencias. Esta adaptación no es una publicación oficial del proyecto original.
