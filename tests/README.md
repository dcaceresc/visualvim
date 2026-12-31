# Pruebas de VisualVim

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

En Linux se ejecutan 24 casos. En Windows se ejecutan 16. Los seis casos de Python y los de Archivo y GitHub con herramientas simuladas son exclusivos de Linux. El caso de depuración de Python se ejecuta dos veces para cubrir el inicio de una API y la conexión a una API existente.

La [prueba de distribución](integrations/check_package.mjs) necesita `tar`. Empaqueta el binario Release, valida la suma, extrae en una ruta temporal con espacios y acentos y comprueba edición, guardado y detección de recursos incompletos. También prueba el ejecutable aislado frente a un proyecto con su propio `assets/nvim/`.

## Comprobaciones opcionales

Con Roslyn o Lazygit instalados, se pueden probar las integraciones reales en proyectos temporales.

```sh
node tests/workspace/check_search.mjs --roslyn
node tests/integrations/check_lazygit.mjs --real
```

En Linux, `node tools/visual/capture.mjs` genera capturas y verifica los clics en tres tamaños. Consulta los [requisitos de las capturas](../docs/desarrollo.md#ui-33--ajuste-visual-y-capturas).

## Añadir un caso

Crea un archivo `check_*.mjs` en su grupo o `check_*.py` en `linux/`. Usa proyectos temporales y aísla el estado del usuario. El ejecutor descubre los archivos por nombre. Si una prueba Node requiere Linux, inclúyela en `linuxOnly` de [run.mjs](run.mjs). Comprueba la lista con `node tests/run.mjs --list`. El [flujo de CI](../.github/workflows/ci.yml) ejecuta los grupos y recoge automáticamente los casos nuevos. Si creas un grupo, regístralo en el ejecutor y añade su paso en CI.

- [support/terminal.mjs](support/terminal.mjs) controla la pseudoterminal de Neovim y reconstruye la pantalla para las pruebas Node y las capturas.
- [linux/terminal.py](linux/terminal.py) abre la PTY nativa, aísla el estado y espera las respuestas del IDE.
- [linux/api.py](linux/api.py) crea la API .NET temporal y comprueba los puertos y procesos.
