# VisualVim · Propuesta de arquitectura y plan de interfaz

**Revisión del 29 de diciembre de 2026 · Base UI-29**

VisualVim permite abrir una solución, editar código, compilar, ejecutar y depurar desde la terminal. La referencia de diseño es [UI.jpeg](UI.jpeg). El producto que se evalúa aquí es el [prototipo de Rust](prototype/README.md). El [perfil de Neovim](init.lua) se mantiene como una forma independiente de trabajar.

**Recomendación** — Conservar la arquitectura del prototipo y completar los flujos de navegación y Git. Hay **29 etapas de interfaz implementadas** y se proponen **5 etapas adicionales** para cerrar este ciclo. La primera es [UI-30](#ui-30). La última exige evidencia de funcionamiento en ambos sistemas.

| Para consultar | Documento |
|---|---|
| Decisiones, alcance y criterios de aceptación | Esta propuesta |
| Historial de UI-1 a UI-29, tareas pendientes y registro de pruebas | [PLAN-UI.md](PLAN-UI.md) |
| Angular, proyectos de pruebas, publicación y otros lenguajes | [PLAN.md](PLAN.md) |
| Uso actual, requisitos y controles | [Manual del prototipo](prototype/README.md) |
| Diseño inicial, dependencias sugeridas y estimaciones originales | [Propuesta original sin cambios](docs/propuesta-original.md) |

## 1. Qué conservaría

| Propuesta | Qué existe y por qué conservarlo |
|---|---|
| Rust y Ratatui para la interfaz | [main.rs](prototype/src/main.rs) coordina foco, eventos y dibujo. Permite que menús, paneles y diálogos compartan controles y tema. |
| Neovim como editor real | [grid.rs](prototype/src/grid.rs) representa la cuadrícula recibida por RPC. [navigation.lua](prototype/navigation.lua) sincroniza documentos y cursor. Las divisiones comparten el mismo búfer. |
| Explorador a la izquierda y editor central | [tree.rs](prototype/src/tree.rs) y [layout.rs](prototype/src/layout.rs) ya permiten seleccionar archivos, mover paneles y recuperar espacio en terminales estrechas. |
| Salida y terminal independientes | La salida de compilación se conserva mientras el usuario trabaja en su [terminal](prototype/src/shell.rs). F4 enfoca la salida, Alt+J la terminal y F6 abre las tareas. |
| Estado útil y navegación con teclado y ratón | [La barra de estado](prototype/src/bars/status.rs) muestra información del documento. [Alt+G](prototype/src/guide.rs) consulta la rama y los cambios locales. |
| Windows y Linux como destinos | El proyecto separa la gestión de procesos por sistema. [La integración continua](.github/workflows/prototype.yml) define trabajos para Windows y Ubuntu. Falta registrar la ejecución nativa completa en Linux. |

## 2. Qué cambiaría y qué descartaría

Estas decisiones revisan la [propuesta inicial](docs/propuesta-original.md) frente al código que ya existe.

| Idea original | Decisión | Motivo y alternativa |
|---|---|---|
| Un único `PtyWidget` con `portable-pty` y `vt100` para todo | **Descartar la migración** | El editor ya expone celdas, cursor y eventos mediante `nvim --embed` y `ext_linegrid`. La terminal usa otra instancia de Neovim con `jobstart`. Cambiar ambos caminos obliga a repetir las pruebas de entrada, colores, tamaño y cierre. |
| Socket dedicado, named pipe o `--listen` | **Descartar por ahora** | El proceso Rust ya comunica con su Neovim por entrada y salida estándar mediante MessagePack-RPC. Reconsiderar un socket si aparece un cliente externo concreto. |
| Cargar automáticamente LazyVim o el perfil personal | **Descartar como valor predeterminado** | El [init.lua del prototipo](prototype/init.lua) controla atajos, colores y eventos. Una configuración personal puede duplicar barras o interceptar teclas. Mantener separado el perfil de la raíz. |
| Incorporar Tokio, `git2`, `tui-tree-widget` y el resto del manifiesto propuesto | **Descartar la incorporación en bloque** | [Cargo.toml](prototype/Cargo.toml) ya declara Ratatui 0.30 y Crossterm 0.29. El árbol es propio y Git usa `git status`. Añadir una dependencia cuando resuelva una limitación demostrada. |
| Mover el proyecto a la raíz y centralizar todo en `config.toml` | **Aplazar** | Mantener `prototype/` durante la transición. El centro de opciones, el tema y las sesiones ya guardan preferencias. Una migración futura deberá conservar esos datos. |
| Abrir Lazygit con Ctrl+G en un modal fijo del 85 % | **Adaptar en UI-32** | El perfil de la raíz admite Lazygit mediante Snacks. En Rust, Alt+G solo consulta cambios. Añadir una acción opcional en Git, conservar los atajos del editor y ajustar el tamaño al área disponible. |
| Una búsqueda para archivos, símbolos y acciones | **Completar en UI-31** | Ctrl+P busca archivos, F7 busca contenido y Alt+C / Alt+N abren símbolos C#. Falta una entrada común para descubrirlos y ejecutar comandos. |
| Réplica literal de todos los rótulos de la referencia | **Descartar** | Usar el nombre VisualVim, etiquetas en español y datos de la sesión. Omitir Live Share y versiones de Visual Studio que el programa no proporciona. |
| Cinco fases en doce días | **Sustituir** | Las fases mezclaban trabajo terminado y funciones pendientes. Medir el cierre por pruebas y resultados observables. |

### Correspondencia con las cinco fases originales

| Fase original | Estado funcional al revisar UI-29 | Trabajo restante |
|---|---|---|
| 1. Distribución y terminal | Implementada con otra arquitectura | Verificar proporciones y comportamiento en UI-33 y UI-34. |
| 2. Explorador y RPC | Implementada | Mantener las pruebas de apertura, pestañas y cambios externos. |
| 3. Git y barra de estado | Parcial | Integración opcional de Lazygit en UI-32. |
| 4. Salida y tareas | Implementada para el ciclo .NET del prototipo | La generalización a Cargo y otros entornos pertenece a [la etapa 4 funcional](PLAN.md). |
| 5. Buscador y menús | Parcial | Acceso unificado en UI-31. |

## 3. Arquitectura que se mantiene

```text
Terminal de Windows o Linux
└── VisualVim · Rust y Ratatui
    ├── Menús, explorador, pestañas, paneles y preferencias
    ├── Editor → Neovim embebido → búferes, ventanas y LSP
    ├── Terminal → Neovim independiente → intérprete del sistema
    ├── Tareas → SDK de .NET → salida y problemas
    ├── Depuración → cliente DAP → NetCoreDbg
    └── Git → consulta de estado y cambios
        └── UI-32 propuesta → Lazygit opcional
```

| Aspecto | Windows | Linux |
|---|---|---|
| Intérprete integrado | `pwsh`, después Windows PowerShell | Ruta absoluta válida de `$SHELL`, después `/bin/sh` |
| Estado de usuario | `%LOCALAPPDATA%\visualvim-poc` | `$XDG_STATE_HOME/visualvim-poc` o `~/.local/state/visualvim-poc` |
| Control de procesos | Job Objects | Grupos de procesos y señales |
| Evidencia disponible | Pruebas locales del prototipo y de la interfaz | Compilación cruzada de comprobación y Clippy desde Windows. Ejecución nativa pendiente. |

Los cambios de UI deben respetar la separación entre documentos, preferencias y copias de recuperación. Las copias de UI-27 contienen texto local sin cifrar. Las pruebas y capturas utilizarán datos de ejemplo.

## 4. Plan integrado de interfaz

El alcance propuesto termina en UI-34. Los criterios que siguen definen el trabajo. [PLAN-UI.md](PLAN-UI.md) registra el avance. La numeración UI es independiente de las etapas funcionales de [PLAN.md](PLAN.md).

<a id="ui-30"></a>
### UI-30 · Mapa de código y desplazamiento

**Objetivo.** Localizar una zona del archivo y sus incidencias sin perder la posición actual.

- Reservar una columna opcional en el borde derecho de la vista activa. Representar el tramo visible, errores, avisos y puntos de interrupción. Mostrar líneas modificadas solo cuando se conozca su ubicación. Si solo existe el indicador de búfer modificado, conservar el asterisco de la pestaña.
- Permitir clic, arrastre y navegación por teclado. Preservar el margen de números, el clic sobre el texto y las divisiones de UI-25. En espacios reducidos, priorizar el código.
- **Se acepta cuando** un archivo de 1 000 líneas permite alcanzar inicio, centro y final después de redimensionar. Los marcadores se actualizan tras corregir un error o retirar un punto de interrupción. Un archivo vacío, uno corto y una vista dividida conservan un cursor válido. Las marcas se distinguen con `NO_COLOR`.

<a id="ui-31"></a>
### UI-31 · Búsqueda unificada

**Objetivo.** Llegar a un archivo, símbolo o comando desde el buscador superior de la referencia.

- Conservar la búsqueda de archivos como modo inicial de Ctrl+P. Añadir modos visibles para texto, símbolos del documento y comandos. Reutilizar los resultados de UI-21 y UI-29 y las acciones de los menús.
- Mantener F7, Alt+C y Alt+N. Mostrar el atajo de cada comando y deshabilitar las acciones que la sesión actual no admite.
- **Se acepta cuando** se puede abrir un archivo, saltar a un método y abrir Opciones desde el mismo control. Esc devuelve el foco al origen. Las respuestas tardías y los clics sobre resultados que cambiaron no ejecutan otra acción. Probar con y sin Roslyn.

<a id="ui-32"></a>
### UI-32 · Git y Lazygit opcional

**Objetivo.** Consultar cambios o abrir Lazygit sin salir del espacio de trabajo.

- Conservar Alt+G para consulta. Añadir **Git → Abrir Lazygit** cuando el ejecutable y el repositorio estén disponibles. Explicar la indisponibilidad en los demás casos.
- Probar primero la infraestructura de terminal existente en una sesión aislada. Mantener la terminal del usuario, su directorio y sus procesos. Enviar las teclas a Lazygit mientras tenga el foco y recuperar el panel anterior cuando el proceso termine.
- **Se acepta cuando** abrir, redimensionar y cerrar Lazygit actualiza la rama y el árbol sin cerrar el intérprete del usuario. Verificar también un directorio sin Git y una instalación sin Lazygit. Usar un repositorio temporal sin remoto.

<a id="ui-33"></a>
### UI-33 · Ajuste visual contra la referencia

**Objetivo.** Comprobar la composición de [UI.jpeg](UI.jpeg) con una captura actual del prototipo en el mismo escenario. Las [revisiones iniciales](docs/revision-ui.html) y la [auditoría de controles](docs/auditoria-tema-controles.html) son antecedentes históricos.

| Zona | Qué comparar y corregir |
|---|---|
| Cabecera | Identidad, legibilidad del menú, campo de búsqueda y estado Git sin recortes ni solapamientos. |
| Explorador | Aproximadamente 23 % del ancho en la distribución inicial amplia, sangría, selección, archivo activo y acceso a Dependencias y NuGet. |
| Editor | Pestaña activa, indicador de cambios, número y resaltado de línea, colores de C#, sugerencias y visibilidad del cursor. |
| Panel inferior | Aproximadamente un cuarto de la altura inicial. Salida y terminal lado a lado cuando quepan. Conservar las proporciones elegidas por el usuario. |
| Estado | Rama, conexión, destino .NET, modo, línea, columna, codificación y foco con prioridad explícita al reducir el ancho. |

- **Se acepta cuando** existe una comparación antes/después con el tema Visual Studio TUI a 164×38 y 80×24, más una comprobación a 52×12 sin color. Documentar diferencias intencionales, incluidos los controles nuevos. No debe haber texto superpuesto ni regiones de clic desplazadas.

<a id="ui-34"></a>
### UI-34 · Validación y cierre multiplataforma

**Objetivo.** Demostrar que la misma versión se puede usar en Windows y Linux.

- Ejecutar la [matriz de verificación](PLAN-UI.md#verificacion) en ambos sistemas y registrar revisión, terminal, herramientas, resultado y evidencia. Incluir una sesión con Roslyn real y otra sin servidor.
- Comprobar edición, búsqueda, recuperación, depuración y cierre de procesos en una solución temporal. Medir inicio, latencia p95 de entrada a pantalla, memoria y CPU en reposo frente a la base de UI-29 bajo la misma carga.
- **Se acepta cuando** ambas plataformas completan los recorridos críticos, se puede recuperar un borrador sin sobrescribir el original y no quedan procesos propios al salir. Registrar las diferencias de rendimiento y resolver las regresiones que impidan trabajar. Una comprobación cruzada por sí sola deja la validación nativa pendiente.

## 5. Límite de esta entrega

UI-30, UI-31 y UI-32 pueden desarrollarse de forma independiente. UI-33 compara el conjunto integrado. UI-34 cierra el ciclo. Cualquier ampliación posterior requiere definir un nuevo objetivo y su prueba de aceptación. Angular, las pruebas del producto, la publicación y otros lenguajes siguen en el plan funcional.
