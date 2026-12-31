# VisualVim como aplicación Rust

Propuesta de integración en `main` desde `feat/visualvim-rust`. El único punto de entrada será el IDE en Rust, `visualvim`. Desde la raíz se puede ejecutar `cargo run --locked -- <ruta>`. Neovim funciona como motor de edición embebido.

## Punto de partida

La [estructura original](propuesta-original.md#3-estructura-del-proyecto) separa el estado, los eventos, la presentación y los servicios. La [revisión de arquitectura](../propuesta.md#3-arquitectura-que-se-mantiene) documenta las decisiones probadas con Neovim. Esta propuesta retoma la separación original y da por terminada la etapa en que se aplazó el traslado a la raíz.

El paquete de Cargo ya se llama `visualvim`. Se mantendrá un solo paquete y un solo binario Rust. El editor seguirá usando Neovim embebido por MessagePack-RPC. La terminal y Lazygit conservarán procesos independientes. El cambio de estructura mantiene Ratatui, los hilos y los canales actuales.

## Árbol de destino

```text
visualvim/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── src/
│   ├── main.rs
│   ├── app/                 Estado, ciclo de vida, foco y coordinación
│   ├── event/               Mensajes, teclado y ratón
│   ├── config/              Opciones, rutas, sesiones y recuperación
│   ├── ui/
│   │   ├── bars/            Menú, herramientas y estado
│   │   ├── layout/          Espacio, acoplamiento y tamaño
│   │   ├── explorer/        Árbol, dependencias y NuGet
│   │   ├── editor/          Cuadrícula, pestañas, grupos y mapa
│   │   ├── bottom/          Salida, terminal e inspector
│   │   ├── dialogs/         Archivo, búsqueda, proyectos, ayuda y opciones
│   │   └── theme/           Estilos y selector de temas
│   └── core/
│       ├── nvim/            Proceso, RPC y eventos de redibujado
│       ├── terminal/        Gestión de sesiones de terminal y Lazygit
│       ├── platform/        Procesos Unix y Windows, herramientas y diálogos nativos
│       ├── workspace/       Carpetas, archivos y búsquedas
│       ├── dotnet/          Soluciones, proyectos, perfiles, MSBuild y ejecución
│       ├── dap/             Depuración y puntos de interrupción
│       ├── git.rs           Lectura de rama y cambios locales
│       └── github.rs        Consultas de issues y pull requests mediante gh
├── assets/
│   ├── nvim/                Lua y after/syntax del editor embebido
│   └── colors/              Paletas de la interfaz y el editor
├── tests/
│   ├── run.mjs              Ejecución por grupo y plataforma
│   ├── editor/              Edición, pestañas y símbolos
│   ├── workspace/           Archivos, preferencias, sesiones y búsqueda
│   ├── ui/                  Distribución, tamaños y foco
│   ├── integrations/        Terminal, Lazygit y GitHub
│   ├── dotnet/              Ejecución y depuración multiplataforma
│   ├── linux/               PTY nativa y utilidades Python para .NET
│   └── support/             Control compartido de terminal en Node.js
├── tools/package.mjs        Paquete nativo y suma SHA-256
├── tools/visual/            Generador de capturas
├── INSTALL.md               Instalación y actualización
├── docs/                    Manual, planes, decisiones y capturas
└── .github/workflows/ci.yml
```

## Cómo repartir el código existente

| Origen en `src/` | Responsabilidad de destino |
|---|---|
| `main.rs` | Dejar la entrada y la restauración de la terminal en `main`. Mover `start` y RPC a `core/nvim`, `Message` y `keyboard` a `event`, el ciclo y la elección de foco a `app`. |
| `input.rs`, `pointer.rs` | Traducir entrada en `event`. La interfaz calcula las zonas de clic. La aplicación decide qué acción ejecutar. |
| `workspace.rs` | Separar las rutas de trabajo, la evaluación de proyectos .NET y la persistencia. El estado por proyecto pertenece a `config`. |
| `navigation.rs`, `files.rs`, `selector.rs`, `symbols.rs` | Coordinar apertura, guardado y navegación en `app`. Mantener los diálogos en `ui` y las operaciones de archivos y proyectos en `core`. |
| `tasks.rs`, `runner.rs`, `dap.rs` | Separar la vista de salida e inspección del control de tareas, los procesos de .NET y el cliente DAP. |
| `shell.rs`, `shell/lazygit.rs`, `guide.rs`, `github.rs` | Compartir el manejo de terminales. Extraer la lectura de Git de la ayuda. Mantener Lazygit como único gestor de versiones y GitHub como consulta. |
| `settings.rs`, `recovery.rs` | Separar opciones y recuperación de sus pantallas. Conservar formatos y copias del usuario. |

La aplicación recibe eventos y coordina los servicios. La interfaz dibuja el estado y devuelve acciones. Los servicios devuelven datos y errores sin depender de Ratatui. Por ejemplo, al ejecutar un proyecto, `app` selecciona Salida, `core/dotnet` comunica el progreso y `ui/bottom` lo muestra. La terminal permanece disponible hasta que el usuario la solicite.

## Seguimiento de la integración

| Etapa | Entrega | Estado |
|---|---|---|
| INT-01 | Crear la rama de integración desde `7f515b0` | Completa |
| INT-02 | Retirar el perfil independiente y sus lanzadores | Completa |
| INT-03 | Consolidar UI-30 a UI-33 y los ajustes del IDE | Completa |
| INT-04 | Trasladar el paquete Rust a la raíz | Completa |
| INT-05 | Organizar recursos y migrar la configuración sin perder datos | Completa |
| INT-06 | Separar aplicación y eventos | Completa |
| INT-07 | Modularizar la interfaz | Completa |
| INT-08 | Modularizar los servicios internos | Completa |
| INT-09 | Organizar pruebas y utilidades | Completa |
| INT-10 | Actualizar la integración continua | Completa |
| INT-11 | Preparar distribución e instalación | Completa |
| INT-12 | Publicar el manual y las guías del proyecto | Completa |
| INT-13 | Completar UI-34 en Linux y Windows nativos | Completa |
| INT-14 | Preparar el PR hacia `main` | Pendiente |

### Evidencia de INT-03

El commit `dea2975` reúne los cambios del IDE desde UI-29 y las [capturas de UI-33](ui-33/index.html). El directorio de compilación, la caché de Python y el registro de Neovim quedan excluidos de Git.

En Linux pasaron el formato, Clippy con advertencias como errores, 90 pruebas unitarias, la compilación de lanzamiento y el diagnóstico. Se ejecutaron las pruebas Node y Python del [flujo de CI](../.github/workflows/ci.yml), incluida la conexión del depurador por PID. Se probó Lazygit real y se simularon GitHub CLI y el selector gráfico de guardado. La ejecución nativa en Windows se registró en INT-13.

### INT-04 · Paquete en la raíz

Desde la raíz se puede abrir la carpeta actual con `cargo run --release`. Para abrir un archivo concreto, usa `cargo run --release -- README.md`. Consulta los comandos de [prueba](desarrollo.md#verificación) y [diagnóstico](diagnostico.md).

Los archivos de Cargo y `src/` están en la raíz. El Lua interno se carga desde `assets/nvim/`, las pruebas se ejecutan desde `tests/` y las capturas se generan con `node tools/visual/capture.mjs`.

### INT-05 · Recursos y configuración

Las paletas se encuentran en `assets/colors/` y el editor embebido en `assets/nvim/`. El módulo [config](../src/config/mod.rs) reúne las rutas del estado, la persistencia JSON, los ajustes, las sesiones y las copias de recuperación. Las pantallas de opciones y recuperación se mantienen separadas de la persistencia.

La [migración](../src/config/migration.rs) conserva las claves por proyecto, respeta las opciones de privacidad y da prioridad al destino. El [manual](manual.md#migración-desde-el-prototipo) detalla qué se copia y cuándo. Las pruebas [de sesión](../tests/workspace/check_session.mjs) y [de recuperación](../tests/workspace/check_recovery.mjs) simulan la actualización en carpetas temporales.

### INT-06 · Aplicación y eventos

[main.rs](../src/main.rs) procesa los argumentos, inicia el IDE y restaura la terminal al salir. Cada proyecto tiene su propio [estado de aplicación](../src/app/mod.rs), cola de mensajes y proceso de Neovim. Al cambiar de proyecto, la aplicación espera el cierre del editor anterior antes de abrir el siguiente.

[El lector de eventos](../src/event/mod.rs) se comparte entre proyectos y dirige el teclado, el ratón y los cambios de tamaño a la cola activa. Cuando hay una tarea en ejecución, el ciclo revisa su progreso cada 40 ms si no llegan mensajes. En reposo espera al siguiente mensaje.

[core/nvim](../src/core/nvim/mod.rs) gestiona el proceso y el transporte MessagePack. La aplicación decide cómo aplicar las [respuestas y notificaciones](../src/app/rpc.rs), a qué control dirigir [la entrada](../src/app/input.rs) y cuándo [dibujar la interfaz](../src/app/render.rs).

### INT-07 · Interfaz modular

[La interfaz](../src/ui/mod.rs) comparte el foco y los componentes básicos entre siete módulos.

| Módulo | Responsabilidad |
|---|---|
| [bars](../src/ui/bars/mod.rs) | Menús, herramientas y barra de estado |
| [layout](../src/ui/layout/mod.rs) | Tamaño, acoplamiento y controles de los paneles |
| [explorer](../src/ui/explorer/mod.rs) | Árbol de archivos, dependencias y NuGet |
| [editor](../src/ui/editor/mod.rs) | Cuadrícula, pestañas, grupos, símbolos y mapa de código |
| [bottom](../src/ui/bottom/mod.rs) | Salida, problemas, inspección y terminal en un panel compartido |
| [dialogs](../src/ui/dialogs/mod.rs) | Archivo, proyectos, búsqueda, tareas, ayuda, GitHub, opciones y recuperación |
| [theme](../src/ui/theme/mod.rs) | Paletas y selector de temas |

[La aplicación](../src/app/render.rs) coordina el dibujo. [El controlador de tareas](../src/app/tasks.rs) gestiona la ejecución y las acciones disponibles. El panel inferior empieza oculto y conserva la sesión de terminal al cambiar a Salida. La búsqueda devuelve una solicitud de vista previa cuando hay espacio y cambia la selección.

### INT-08 · Servicios internos

[El núcleo](../src/core/mod.rs) agrupa los servicios del IDE. Los módulos de `core/` no importan Ratatui ni Crossterm. La interfaz conserva el dibujo, el foco y los controles. Los trabajos en segundo plano entregan sus resultados por la [cola de eventos](../src/event/mod.rs).

| Servicio | Responsabilidad |
|---|---|
| [nvim](../src/core/nvim/mod.rs) | Ciclo del editor, transporte RPC y [lectura de eventos de redibujado](../src/core/nvim/redraw.rs) |
| [terminal](../src/core/terminal/mod.rs) | Arranque, redimensionamiento y cierre de las sesiones independientes de Terminal y Lazygit |
| [platform](../src/core/platform/mod.rs) | Grupos de procesos, señales, detección de herramientas y diálogo nativo de guardado |
| [workspace](../src/core/workspace/mod.rs) | Rutas, descubrimiento del proyecto, listado de archivos, búsqueda con ripgrep y vistas previas |
| [dotnet](../src/core/dotnet/mod.rs) | Soluciones, perfiles, referencias, plantillas, evaluación MSBuild y [ejecución](../src/core/dotnet/runner.rs) |
| [dap](../src/core/dap/mod.rs) | Cliente NetCoreDbg, sesiones de depuración y puntos de interrupción |
| [git](../src/core/git.rs) | Consulta de rama y cambios locales, y disponibilidad de Lazygit |
| [github](../src/core/github.rs) | Consultas de issues y pull requests con GitHub CLI a petición del usuario |

Lazygit mantiene en exclusiva las operaciones de control de versiones. La terminal del usuario conserva su proceso y sus dimensiones al ocultarse.

### INT-09 · Pruebas y utilidades

La [guía de pruebas](../tests/README.md) describe los seis grupos y sus requisitos. Desde la raíz, `node tests/run.mjs --list` enumera los casos de la plataforma. Tras compilar con `cargo build --release --locked`, `node tests/run.mjs` ejecuta la batería completa. Las pruebas unitarias se mantienen junto a cada módulo Rust.

El [generador de capturas](../tools/visual/capture.mjs) y las pruebas de Node.js comparten el [control de la terminal](../tests/support/terminal.mjs). En Linux, las utilidades de [PTY](../tests/linux/terminal.py) y de [API temporal de .NET](../tests/linux/api.py) son independientes de los casos que las usan.

### INT-10 · Integración continua

[VisualVim](../.github/workflows/ci.yml) ejecuta la misma verificación de Rust desde la raíz en Ubuntu 24.04 y Windows Server 2025. Comprueba formato, Clippy, pruebas unitarias y compilación Release. Después verifica las herramientas y ejecuta el diagnóstico del IDE.

Cada paso de integración llama a [tests/run.mjs](../tests/run.mjs) con un grupo. El ejecutor selecciona los casos de la plataforma y muestra el comando de cada prueba. Linux añade el grupo de Python. Las comprobaciones opcionales con Roslyn y Lazygit reales siguen disponibles en la [guía de pruebas](../tests/README.md).

### INT-11 · Distribución e instalación

[El empaquetador](../tools/package.mjs) genera el archivo nativo y la suma SHA-256 en `target/dist/`. La [guía de instalación](../INSTALL.md) acompaña al ejecutable y a `assets/nvim/`. Las paletas y una copia autónoma de los recursos quedan dentro del binario. [La resolución de recursos](../src/core/nvim/resources.rs) parte de la ubicación del ejecutable y permite instalarlo con Cargo.

[La prueba de instalación](../tests/integrations/check_package.mjs) forma parte del grupo de integraciones de CI. Comprueba el paquete y el ejecutable autónomo en directorios temporales separados del repositorio. La ejecución nativa en Windows se registró en INT-13.

### INT-12 · Manual y guías

El [índice de guías](README.md) reúne el [manual del IDE](manual.md), la [edición de código](editor.md), el [ejemplo de consola .NET](dotnet.md), la [configuración y recuperación](configuracion.md) y el [diagnóstico](diagnostico.md). La [guía de desarrollo](desarrollo.md) conserva los pasos para compilar, verificar y reproducir las capturas.

### INT-13 · Validación nativa de UI-34

El [informe de cierre](ui-34/README.md) detalla las pruebas de `c360eb8` en [Linux](ui-34/linux.txt) y [Windows 11](ui-34/windows.txt), la comparación con UI-29 y las capturas en cinco tamaños. En ambos sistemas se verificaron edición, recuperación, compilación, depuración, Hot Reload, terminal y distribución. Se usaron Roslyn y Lazygit reales. GitHub CLI se simuló localmente.

## Criterios de integración

1. **Consolidar la base funcional.** Registrar UI-30 a UI-33, los ajustes posteriores, las pruebas y las capturas en un cambio separado. Comparar con `main` y revisar los archivos nuevos antes de incluirlos. La rama parte de `7f515b0`, que llega hasta UI-29.
2. **Trasladar el paquete.** Mover Cargo, `src`, recursos y pruebas conservando el contenido donde sea posible. Actualizar la resolución de rutas, los archivos ignorados, los enlaces del manual y la CI en el mismo cambio. Mantener las pruebas unitarias junto al código Rust.
3. **Definir el arranque.** Distribuir el Lua embebido junto al ejecutable y resolverlo desde su ubicación. Probar el paquete fuera del repositorio y desde una carpeta con espacios.
4. **Extraer módulos por responsabilidad.** Empezar por el proceso Neovim y los eventos de `main.rs`. Continuar con .NET en `workspace.rs`, navegación y tareas. Mantener compilación y pruebas verdes tras cada extracción. Separar estos cambios de los movimientos de archivos para facilitar la revisión.
5. **Validar y presentar.** Completar [UI-34](../PLAN-UI.md) en Linux y Windows nativos. Adjuntar al PR los resultados de formato, Clippy, pruebas Rust, integración y capturas. Describir la instalación y cómo volver a la versión previa.

## Compatibilidad que debe quedar probada

- Comprobar la migración de `visualvim-poc` a `visualvim` en Linux y Windows con datos de ejemplo, incluido un destino con preferencias existentes.
- Abrir una carpeta y una solución .NET, guardar, cerrar y recuperar documentos. Verificar compilación, ejecución, depuración, Hot Reload y cierre de procesos.
- Mantener Salida y Terminal ocultas al inicio y mutuamente excluyentes. Verificar el modo, la rama a la derecha, el clic en Lazygit y las consultas de GitHub.
- Comprobar el arranque de `visualvim` en ambos sistemas. En un entorno sin plugins personales, el ejecutable Rust debe poder abrir y editar archivos.
