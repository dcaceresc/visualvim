# VisualVim

**Español** · [English](README.en.md)

IDE de terminal para Linux y Windows escrito en Rust con Ratatui. Usa Neovim embebido para editar código y un cliente DAP en Rust para depurar proyectos .NET.

[Instalación](INSTALL.md) · [Manual del IDE](docs/manual.md) · [Guías del proyecto](docs/README.md) · [Diagnóstico](docs/diagnostico.md) · [Desarrollo y pruebas](docs/desarrollo.md)

El español es el idioma predeterminado. Para cambiar a inglés pulsa **Alt+,**, busca `idioma`, elige **English** con → y pulsa **Enter**. [Configurar el idioma](docs/configuracion.md#idioma).

## Inicio

Para usar el IDE instala Neovim 0.12 o posterior y asegúrate de que `nvim` esté en el PATH. Si ya tienes un [paquete portátil](INSTALL.md), extrae su contenido y ejecuta `visualvim .`.

Para compilar desde el repositorio necesitas Rust estable. Desde la raíz, abre la carpeta actual con este comando en Linux o Windows.

```sh
cargo run --release --locked -- .
```

Sustituye el punto por la ruta a una carpeta, solución, proyecto o archivo. Para comprobar las herramientas disponibles, sustituye el punto por `--doctor`.

Para instalar el ejecutable autónomo, usa `cargo install --locked --path .`. Para generar un paquete portátil con los recursos de Neovim y su suma SHA-256, ejecuta `node tools/package.mjs` con Node.js 22 o posterior y `tar`. El resultado queda en `target/dist/`. Consulta la [guía de instalación y actualización](INSTALL.md).

En el primer inicio, el IDE [importa las preferencias, sesiones y borradores del prototipo](docs/manual.md#migración-desde-el-prototipo). Conserva `visualvim-poc` y respeta los archivos existentes en `visualvim`.

## Uso

Practica con una [aplicación de consola .NET](docs/dotnet.md), consulta los [atajos del editor](docs/editor.md) o aprende a [restaurar sesiones y recuperar documentos](docs/configuracion.md#restaurar-el-espacio-de-trabajo).

| Atajo | Acción |
|---|---|
| F1 | Mostrar el explorador |
| F2 | Elegir proyecto y perfil de ejecución |
| Ctrl+P | Buscar archivos, texto, símbolos y comandos |
| Ctrl+S | Guardar |
| F6 | Abrir las tareas de .NET |
| F9 | Alternar un punto de interrupción |
| F5 | Iniciar o continuar la depuración |
| F4 | Mostrar u ocultar la salida |
| Alt+J | Mostrar u ocultar la terminal |
| Alt+G | Abrir Lazygit |
| Alt+H | Consultar la ayuda del panel activo |

## Herramientas opcionales

- El SDK de .NET permite compilar y ejecutar proyectos. NetCoreDbg permite depurarlos y Roslyn proporciona navegación y autocompletado para C#.
- Instala `rg` para buscar texto en el proyecto.
- Git muestra la rama y los cambios locales. Haz clic en la rama para abrir Lazygit.
- Para consultar issues y pull requests desde el menú Git, instala GitHub CLI y ejecuta `gh auth login`.
