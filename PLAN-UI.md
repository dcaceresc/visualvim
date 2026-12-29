# VisualVim · Seguimiento del plan de interfaz

**Corte de UI-29 · 29 etapas implementadas · 5 propuestas para el cierre**

La [propuesta integrada](propuesta.md) explica el diseño, las decisiones técnicas y los criterios de aceptación. Este archivo sirve para marcar el avance. [PLAN.md](PLAN.md) sigue las funciones del producto en paralelo. Las cinco fases históricas de la propuesta no se suman a las etapas UI.

## Próximas entregas

Marcar una etapa cuando cumpla los criterios enlazados y tenga evidencia reproducible. Conservar el resultado por plataforma aunque difiera entre Windows y Linux.

- [ ] [UI-30 · Mapa de código y desplazamiento](propuesta.md#ui-30) — Próxima etapa. Validar marcadores, desplazamiento, clics y divisiones con archivos de distinto tamaño.
- [ ] [UI-31 · Búsqueda unificada](propuesta.md#ui-31) — Conectar archivos, contenido, símbolos y comandos. Comprobar filtros, cancelación y restauración del foco.
- [ ] [UI-32 · Git y Lazygit opcional](propuesta.md#ui-32) — Probar el ciclo de apertura y cierre, la ausencia de la herramienta y la conservación de la terminal.
- [ ] [UI-33 · Ajuste visual](propuesta.md#ui-33) — Comparar capturas de la versión integrada con [UI.jpeg](UI.jpeg). Registrar diferencias justificadas y correcciones.
- [ ] [UI-34 · Cierre multiplataforma](propuesta.md#ui-34) — Ejecutar la matriz nativa y publicar los resultados en el registro de este documento.

## Historial implementado

Cada fila identifica el resultado visible y una fuente para comprobarlo. La columna de referencia señala el código o las pruebas actuales. No implica que exista una captura histórica de cada etapa.

| Etapa | Resultado | Referencia |
|---|---|---|
| UI-1 | Contraste y foco de paneles | [Captura](docs/ui-1.png) |
| UI-2 | Acciones según el estado de ejecución | [Captura](docs/ui-2.png) |
| UI-3 | Pestañas y árbol de la solución | [Captura](docs/ui-3.png) |
| UI-4 | Problemas y salida de compilación | [Captura](docs/ui-4.png) |
| UI-5 | Inspección durante una pausa | [Captura](docs/ui-5.png) |
| UI-6 | Inicio, ayuda y comandos | [Captura](docs/ui-6.png) |
| UI-7 | Botones y enlaces de Inicio | [Captura](docs/ui-7.png) |
| UI-8 | Foco, selección y pestañas | [Captura](docs/ui-8.png) |
| UI-9 | Tema compartido con Neovim | [Captura](docs/ui-9.png) |
| UI-10 | Selector de temas | [Captura](docs/ui-10.png) |
| UI-11 | Validación visual en terminal | [Captura](docs/ui-11.png) |
| UI-12 | Distribución de la referencia | [Distribución](prototype/src/layout.rs) |
| UI-13 | Tema inicial Visual Studio TUI | [Paleta](colors/visualstudio-tui.json) |
| UI-14 | Barra superior y acceso a búsqueda | [Barras](prototype/src/bars.rs) |
| UI-15 | Explorador, dependencias y NuGet | [Explorador](prototype/src/tree.rs) |
| UI-16 | Editor y sugerencias | [Prueba de C#](prototype/check_completion.mjs) |
| UI-17 | Salida y terminal integrada | [Prueba de terminal](prototype/check_shell.mjs) |
| UI-18 | Estado de Git, proyecto y documento | [Estado](prototype/src/bars/status.rs) |
| UI-19 | Proporciones y adaptación al tamaño | [Prueba de interfaz](prototype/check_ui.mjs) |
| UI-20 | Iconos y resaltado de C# | [Prueba de sintaxis](prototype/check_completion.mjs) |
| UI-21 | Menús, búsqueda y vista previa | [Prueba de editor](prototype/check_editor.mjs) |
| UI-22 | Ajuste de paneles por arrastre | [Prueba de distribución](prototype/check_layout.mjs) |
| UI-23 | Acoplamiento, ocultación y maximización | [Acoplamiento](prototype/src/layout/dock.rs) |
| UI-24 | Orden, fijación y cierre de pestañas | [Prueba de pestañas](prototype/check_tabs.mjs) |
| UI-25 | Grupos de edición | [Prueba de grupos](prototype/check_groups.mjs) |
| UI-26 | Restauración del espacio de trabajo | [Prueba de sesiones](prototype/check_session.mjs) |
| UI-27 | Recuperación de borradores | [Prueba de recuperación](prototype/check_recovery.mjs) |
| UI-28 | Centro de configuración | [Prueba de opciones](prototype/check_settings.mjs) |
| UI-29 | Navegación por tipos y miembros de C# | [Prueba de símbolos](prototype/check_symbols.mjs) |

<a id="verificacion"></a>
## Matriz de verificación

**Base registrada hasta UI-29.** En Windows se informaron 83 pruebas de Rust aprobadas, compilación Release y pruebas de terminal. Se comprobó Clippy para ambos destinos. La prueba de símbolos usó archivos C# locales y una respuesta LSP simulada. La ejecución nativa en Linux, la integración con Roslyn real y las capturas de cierre siguen pendientes. Estos antecedentes no certifican las cinco etapas futuras.

| Comprobación | Criterio | Evidencia que registrar |
|---|---|---|
| Compilación | Ejecutar desde `prototype/` los comandos del [manual](prototype/README.md#verificación) y la [matriz de CI](.github/workflows/prototype.yml) | Revisión de código, sistema, versión de herramientas, resultado y enlace al registro |
| Distribución | 52×12, 80×24, 100×30, 140×40 y 164×38. Reducir y ampliar con un búfer modificado | Capturas y prueba de clic en la misma línea después del cambio de tamaño |
| Legibilidad | Cinco temas en color y con `NO_COLOR=1`. Foco y selección distinguibles mediante teclado y ratón | Tema, tamaño, contraste observado y controles recortados |
| Edición y navegación | Abrir una solución, buscar, saltar a un símbolo, dividir, editar, guardar y reabrir | Resultado con Roslyn y sin él. Distinguir respuestas simuladas de un servidor real |
| Recuperación | Interrumpir una sesión de ejemplo con cambios pendientes y modificar el original en disco | Copia recuperada en otra pestaña y original intacto |
| Herramientas | Ejecutar una API temporal, detenerse en un breakpoint, continuar y cerrar. Repetir Git con y sin Lazygit | Salida, retorno del foco, procesos cerrados y terminal conservada |
| Rendimiento | Comparar la misma carga y terminal con UI-29 | Inicio, latencia p95, memoria y CPU en reposo. Explicar diferencias |

### Registro de cierre

| Entrega | Windows nativo | Linux nativo | Evidencia |
|---|---|---|---|
| UI-30 | Pendiente | Pendiente | Pruebas de marcadores y salto |
| UI-31 | Pendiente | Pendiente | Pruebas de búsqueda y foco |
| UI-32 | Pendiente | Pendiente | Pruebas de Git y terminal |
| UI-33 | Pendiente | Pendiente | Comparativa con la referencia |
| UI-34 | Pendiente | Pendiente | Ejecuciones de CI, prueba con Roslyn y mediciones |

Al incorporar un resultado, anotar la fecha, la revisión del código, la terminal, el escenario, el resultado y la ruta de la evidencia. Si una validación falla, registrar el fallo y mantener abierta la etapa afectada.
