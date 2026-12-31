# VisualVim · Seguimiento del plan de interfaz

**UI-34 · 34 de 34 etapas completadas**

La [propuesta integrada](propuesta.md) explica el diseño, las decisiones técnicas y los criterios de aceptación. Este archivo sirve para marcar el avance. [PLAN.md](PLAN.md) sigue las funciones del producto en paralelo. Las cinco fases históricas de la propuesta no se suman a las etapas UI.

## Cierre multiplataforma

- [x] [UI-34 · Cierre multiplataforma](propuesta.md#ui-34) — [Resultados nativos](#registro-de-cierre) de Linux y Windows 11.

## Historial implementado

Cada fila identifica el resultado visible y una fuente para comprobarlo. La columna de referencia señala el código o las pruebas actuales. No implica que exista una captura histórica de cada etapa.

| Etapa | Resultado | Referencia |
|---|---|---|
| UI-1 | Contraste y foco de paneles | [Guía](docs/manual.md#contraste-y-foco) |
| UI-2 | Acciones según el estado de ejecución | [Guía](docs/dotnet.md#acciones-según-la-sesión) |
| UI-3 | Pestañas y árbol de la solución | [Guía](docs/editor.md) |
| UI-4 | Problemas y salida de compilación | [Guía](docs/dotnet.md#problemas-y-salida) |
| UI-5 | Inspección durante una pausa | [Guía](docs/dotnet.md#inspección-durante-una-pausa) |
| UI-6 | Inicio, ayuda y comandos | [Guía](docs/manual.md#inicio-ayuda-y-comandos) |
| UI-7 | Botones y enlaces de Inicio | [Guía](docs/configuracion.md#botones-y-enlaces-de-inicio) |
| UI-8 | Foco, selección y pestañas | [Guía](docs/configuracion.md#foco-selección-y-pestañas) |
| UI-9 | Tema compartido con Neovim | [Guía](docs/configuracion.md#tema-compartido-con-neovim) |
| UI-10 | Selector de temas | [Guía](docs/configuracion.md#selector-de-tema) |
| UI-11 | Validación visual en terminal | [Guía](docs/desarrollo.md#validación-visual-en-terminal) |
| UI-12 | Distribución de la referencia | [Distribución](src/ui/layout/mod.rs) |
| UI-13 | Tema inicial Visual Studio TUI | [Paleta](assets/colors/visualstudio-tui.json) |
| UI-14 | Barra superior y acceso a búsqueda | [Barras](src/ui/bars/mod.rs) |
| UI-15 | Explorador, dependencias y NuGet | [Explorador](src/ui/explorer/mod.rs) |
| UI-16 | Editor y sugerencias | [Prueba de C#](tests/editor/check_completion.mjs) |
| UI-17 | Salida y terminal integrada | [Prueba de terminal](tests/integrations/check_shell.mjs) |
| UI-18 | Estado de Git, proyecto y documento | [Estado](src/ui/bars/status.rs) |
| UI-19 | Proporciones y adaptación al tamaño | [Prueba de interfaz](tests/ui/check_ui.mjs) |
| UI-20 | Iconos y resaltado de C# | [Prueba de sintaxis](tests/editor/check_completion.mjs) |
| UI-21 | Menús, búsqueda y vista previa | [Prueba de editor](tests/editor/check_editor.mjs) |
| UI-22 | Ajuste de paneles por arrastre | [Prueba de distribución](tests/ui/check_layout.mjs) |
| UI-23 | Acoplamiento, ocultación y maximización | [Acoplamiento](src/ui/layout/dock.rs) |
| UI-24 | Orden, fijación y cierre de pestañas | [Prueba de pestañas](tests/editor/check_tabs.mjs) |
| UI-25 | Grupos de edición | [Prueba de grupos](tests/editor/check_groups.mjs) |
| UI-26 | Restauración del espacio de trabajo | [Prueba de sesiones](tests/workspace/check_session.mjs) |
| UI-27 | Recuperación de borradores | [Prueba de recuperación](tests/workspace/check_recovery.mjs) |
| UI-28 | Centro de configuración | [Prueba de opciones](tests/workspace/check_settings.mjs) |
| UI-29 | Navegación por tipos y miembros de C# | [Prueba de símbolos](tests/editor/check_symbols.mjs) |
| UI-30 | Mapa de código y desplazamiento en la vista activa | [Prueba del mapa](tests/editor/check_codemap.mjs) |
| UI-31 | Búsqueda unificada de archivos, texto, símbolos y comandos | [Prueba del buscador](tests/workspace/check_search.mjs) |
| UI-32 | Git y Lazygit en una terminal independiente | [Prueba de Lazygit](tests/integrations/check_lazygit.mjs) |
| UI-33 | Ajuste visual en tres tamaños | [Generación de capturas](docs/desarrollo.md#ui-33--ajuste-visual-y-capturas) |

<a id="verificacion"></a>
## Matriz de verificación

**Base registrada hasta UI-29.** En Windows se informaron 83 pruebas de Rust aprobadas, compilación Release y pruebas de terminal. Se comprobó Clippy para ambos destinos. La prueba de símbolos usó archivos C# locales y una respuesta LSP simulada. En ese corte quedaron pendientes Linux nativo, Roslyn real y las capturas de cierre. El registro inferior detalla las pruebas posteriores por etapa.

| Comprobación | Criterio | Evidencia que registrar |
|---|---|---|
| Compilación | Ejecutar desde la raíz del repositorio los comandos del [manual](docs/desarrollo.md#verificación) y la [matriz de CI](.github/workflows/ci.yml) | Revisión de código, sistema, versión de herramientas, resultado y enlace al registro |
| Distribución | 52×12, 80×24, 100×30, 140×40 y 164×38. Reducir y ampliar con un búfer modificado | Capturas y prueba de clic en la misma línea después del cambio de tamaño |
| Legibilidad | Cinco temas en color y con `NO_COLOR=1`. Foco y selección distinguibles mediante teclado y ratón | Tema, tamaño, contraste observado y controles recortados |
| Edición y navegación | Abrir una solución, buscar, saltar a un símbolo, dividir, editar, guardar y reabrir | Resultado con Roslyn y sin él. Distinguir respuestas simuladas de un servidor real |
| Recuperación | Interrumpir una sesión de ejemplo con cambios pendientes y modificar el original en disco | Copia recuperada en otra pestaña y original intacto |
| Herramientas | Ejecutar una API temporal, detenerse en un breakpoint, continuar y cerrar. Repetir Git con y sin Lazygit | Salida, retorno del foco, procesos cerrados y terminal conservada |
| Rendimiento | Comparar la misma carga y terminal con UI-29 | Inicio, latencia p95, memoria y CPU en reposo. Explicar diferencias |

### Registro de cierre

| Entrega | Windows nativo | Linux nativo | Evidencia |
|---|---|---|---|
| UI-30 | Aprobado | Aprobado | [Mapa y desplazamiento](tests/editor/check_codemap.mjs) en RGB y NO_COLOR |
| UI-31 | Aprobado | Aprobado | [Búsqueda, comandos y foco](tests/workspace/check_search.mjs) con análisis local y Roslyn real |
| UI-32 | Aprobado | Aprobado | [Git, Lazygit y continuidad de la terminal](tests/integrations/check_lazygit.mjs) |
| UI-33 | Aprobado | Aprobado | [Reproducir capturas](docs/desarrollo.md#ui-33--ajuste-visual-y-capturas) |
| UI-34 | Aprobado | Aprobado | [Repetir las mediciones](tests/README.md#repetir-la-comparación-de-ui-34) |

**UI-30 · 30 de diciembre de 2026.** Cambios locales sobre `7f515b0`,
Linux, PTY de Neovim 0.12.6 con `xterm-256color`. Desde la raíz del repositorio,
ejecutar `cargo build --release` y `node tests/editor/check_codemap.mjs`. Pasaron los
saltos y el arrastre en 1 000 líneas (145 × 45 y 88 × 25), la ocultación
a 52 × 12, las altas y bajas de diagnósticos de prueba y breakpoints,
los grupos, los archivos cortos y vacíos y la desactivación desde Opciones.
El registro de UI-34 recoge la ejecución nativa posterior.

**UI-31 · 30 de diciembre de 2026.** Cambios locales sobre `7f515b0`,
Linux, PTY de Neovim 0.12.6 con `xterm-256color`. Tras compilar en Release,
`node tests/workspace/check_search.mjs` pasó a 52 × 12 sin color y 145 × 45 en RGB.
`node tests/workspace/check_search.mjs --roslyn` pasó a 145 × 45 con un proyecto temporal
de .NET 10 y respuesta real del servidor. Se verificaron los cuatro modos,
los métodos homónimos, Opciones, los comandos inactivos, la cancelación
del clic y el retorno del foco al árbol, la salida y la terminal.
`cargo test` pasó 84 pruebas, incluidas las de respuestas tardías.
CI ejecuta la variante local. La prueba con Roslyn se ejecuta por separado.

**UI-32 · 30 de diciembre de 2026.** Cambios locales sobre `7f515b0`,
Linux, PTY de Neovim 0.12.6 con `xterm-256color`, Git 2.56.1 y Lazygit
0.67.0. Desde la raíz del repositorio, tras compilar en Release, pasó
`node tests/integrations/check_lazygit.mjs --real`. Se abrió Lazygit desde el menú y el
buscador en un repositorio temporal sin remoto. Se comprobó el cambio
145 × 45 → 96 × 28 → 145 × 45, la ayuda, el cierre, la actualización de
rama y árbol y el retorno al explorador y a la terminal. El intérprete
conservó el PID, el directorio y un proceso hijo que esperaba entrada.
También pasaron los casos sin repositorio, sin Git, sin Lazygit y con una
salida simulada de código 17. CI ejecuta la variante sin `--real`.

**UI-33 · 30 de diciembre de 2026.** Linux, PTY de Neovim 0.12.6,
`xterm-256color`, tema Visual Studio TUI. Las capturas de antes y después
corresponden a UI-32 y UI-33 locales sobre `7f515b0`. La prueba
[visual/capture.mjs](tools/visual/capture.mjs) recrea la vista ajustada.
Se usaron una solución Checkout temporal y sugerencias locales de C#.

| Zona | Resultado frente a [UI.jpeg](UI.jpeg) |
|---|---|
| Cabecera | Se mantienen la identidad de VisualVim y nueve menús en español. F2 identifica el destino y el buscador se adapta al espacio libre. |
| Explorador | 37 de 164 columnas (22,6 %). La sangría y el degradado señalan el archivo activo. Se comprobaron los clics en Dependencias y NuGet. |
| Editor | Se conservan la pestaña, el lenguaje, los números, el resaltado de C# y la línea activa. El asterisco se actualiza al editar. El mapa de UI-30 sigue visible en vistas amplias. En 52 × 12 el menú sin borde muestra dos sugerencias en vídeo inverso. |
| Panel inferior | Oculto al iniciar. Salida y Terminal se alternan a ancho completo y comparten la altura elegida. La captura de compilación ocupa 9 de 38 filas (23,7 %). |
| Estado | El modo se distingue por color a la izquierda. A la derecha, la rama abre Lazygit y se agrupa con la versión de .NET. En 80 × 24 se ven UTF-8 y LF. En 52 × 12 se conserva la posición. |

Pasaron los clics en el texto, el buscador, F2 y Salida
en los tres tamaños. La comparación cubre el escenario capturado en Linux.
La matriz de UI-34 amplía la cobertura a cinco tamaños.

**Ajustes posteriores a UI-33.** Se renovaron las capturas finales. Alt+G
abre Lazygit, al igual que un clic en la rama de la última fila. En Linux
pasaron las pruebas con Lazygit real y las [consultas de GitHub](tests/integrations/check_github.mjs)
con un ejecutable simulado. La integración con una cuenta real queda sin validar.

**UI-34 · 31 de diciembre de 2026.** Se verificó el código de `c360eb8` en Linux con PTY y en Windows 11 con ConPTY. Se aprobaron 102 pruebas unitarias por sistema, 24 casos de integración en Linux y 18 en Windows. Las cuadrículas de texto coincidieron tras redimensionar el editor con cambios pendientes. El commit `462df2a` conserva el informe, las capturas y las mediciones frente a UI-29.

Al incorporar un resultado, anotar la fecha, la revisión del código, la terminal, el escenario, el resultado y la ruta de la evidencia. Si una validación falla, registrar el fallo y mantener abierta la etapa afectada.
