# Pruebas de VisualVim

**Español** · [English](README.en.md)

Desde la raíz, ejecuta las pruebas de Rust y compila el binario que usarán las pruebas de integración.

```sh
cargo test --locked
cargo build --release --locked
node tests/run.mjs --list
node tests/run.mjs
```

El [ejecutor](run.mjs) inicia un proceso por prueba, en serie, y se detiene al primer fallo. Usa el binario de `target/release`. Vuelve a compilarlo después de cambiar Rust. Las pruebas unitarias permanecen junto a los módulos de `src/`.

Para revisar solo algunas áreas, ejecuta `node tests/run.mjs editor ui`. Para repetir un fallo, copia la línea del caso que muestra el ejecutor, por ejemplo `node tests/editor/check_tabs.mjs`.

| Grupo | Cobertura |
|---|---|
| [editor](editor/) | Edición, pestañas, grupos, autocompletado, símbolos y mapa |
| [workspace](workspace/) | Archivos, búsqueda, preferencias, sesiones y recuperación |
| [ui](ui/) | Temas, foco, tamaños de terminal y distribución |
| [integrations](integrations/) | Terminal, Lazygit, GitHub CLI simulado y paquete portátil |
| [dotnet](dotnet/) | Compilación, ejecución, Hot Reload y depuración |
| [linux](linux/) | PTY nativa, mediciones, selector, navegación, ejecución y depuración con inicio y conexión por PID |

## Requisitos

Se usan Node.js 22 o posterior, Neovim, Git y ripgrep. Los casos de .NET requieren SDK y ASP.NET Core 10, NetCoreDbg, puertos locales y permiso para depurar procesos propios. En Linux también se necesita Python 3. El [manual](../docs/desarrollo.md#verificación) describe la cobertura y las herramientas del entorno de CI.

En Windows usa una ruta temporal corta para que Neovim pueda crear los archivos de intercambio. La prueba de Archivo usa el menú para las combinaciones extendidas que ConPTY no transmite.

En Linux se ejecutan 24 casos. En Windows se ejecutan 18. Ambos sistemas prueban Archivo con el gestor integrado y compilan con Rust un [sustituto de GitHub CLI](support/gh.rs) que registra los argumentos en el proyecto temporal. Linux añade la simulación de Zenity y seis casos de Python. El caso de depuración de Python se ejecuta dos veces para cubrir el inicio de una API y la conexión a una API existente.

La [prueba de distribución](integrations/check_package.mjs) necesita `tar`. Empaqueta el binario Release, valida la suma, extrae en una ruta temporal con espacios y acentos y comprueba edición, guardado y detección de recursos incompletos. También prueba el ejecutable aislado frente a un proyecto con su propio `assets/nvim/`.

## Comprobaciones opcionales

Con Roslyn o Lazygit instalados, se pueden probar las integraciones reales en proyectos temporales.

```sh
node tests/workspace/check_search.mjs --roslyn
node tests/integrations/check_lazygit.mjs --real
```

En Linux, `node tools/visual/capture.mjs` genera capturas y verifica los clics en cinco tamaños. Consulta los [requisitos de las capturas](../docs/desarrollo.md#ui-33--ajuste-visual-y-capturas).

## Repetir la comparación de UI-34

Para guardar la cuadrícula de texto después de cada cambio de tamaño, ejecuta `node tests/ui/check_ui.mjs --capture`. Los archivos se generan en `target/ui-34/linux/` o `target/ui-34/win32/`. La prueba comprueba la posición del cursor tras hacer clic en la misma línea, incluso con cambios sin guardar.

Para comparar la versión actual con UI-29, ejecuta estos comandos desde la raíz, con un directorio de referencia nuevo. La extracción conserva las paletas y la configuración Lua que necesita el prototipo.

```sh
cargo build --release --locked
git archive --format=tar -o target/ui29.tar 7f515b0 prototype colors
mkdir target/ui29
tar -xf target/ui29.tar -C target/ui29
cargo build --release --locked --manifest-path target/ui29/prototype/Cargo.toml
node tests/support/benchmark.mjs target/ui29/prototype/target/release/visualvim target/release/visualvim
```

En Windows añade `.exe` a las dos rutas de ejecutables. En ambos sistemas conserva la carpeta de UI-29 durante la medición. El [comparador](support/benchmark.mjs) alterna tres veces los ejecutables, escribe 60 caracteres por sesión y verifica el archivo guardado. En Linux necesita `/proc` y `getconf`. En Windows consulta el conjunto de trabajo y los tiempos de CPU con PowerShell y CIM. Consulta el [registro de UI-34](../PLAN-UI.md#registro-de-cierre) para ver los resultados de la validación.

## Añadir un caso

Crea un archivo `check_*.mjs` en su grupo o `check_*.py` en `linux/`. Usa proyectos temporales y aísla el estado del usuario. El ejecutor descubre los archivos por nombre. Comprueba la lista con `node tests/run.mjs --list`. El [flujo de CI](../.github/workflows/ci.yml) ejecuta los grupos y recoge automáticamente los casos nuevos. Si creas un grupo, regístralo en el ejecutor y añade su paso en CI.

- [support/terminal.mjs](support/terminal.mjs) controla la pseudoterminal de Neovim y reconstruye la pantalla para las pruebas Node y las capturas.
- [linux/terminal.py](linux/terminal.py) abre la PTY nativa, aísla el estado y espera las respuestas del IDE.
- [linux/api.py](linux/api.py) crea la API .NET temporal y comprueba los puertos y procesos.
