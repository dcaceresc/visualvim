# VisualVim · Plan de desarrollo

**Objetivo** — Desde un panel de Herdr, abrir una solución .NET con frontend Angular, revisar cambios, ejecutar la aplicación, depurar un endpoint y comprobar la corrección sin abrir Visual Studio.

**Próxima entrega funcional** — Etapa 2. Angular y navegación entre componentes y plantillas.

**Interfaz** — La [propuesta integrada](propuesta.md) revisa la arquitectura y define los criterios de aceptación. El [plan de UI](PLAN-UI.md) reúne el historial y el seguimiento desde UI-30. La numeración de interfaz es independiente de las etapas funcionales.

## Alcance y responsabilidades

| Componente | Responsabilidad |
|---|---|
| Herdr | Espacios de trabajo, terminales y agentes. VisualVim también funciona fuera de Herdr. |
| Rust y Ratatui | Interfaz en español, solución activa, perfiles, procesos, salida, pruebas y sesiones de depuración. |
| Neovim embebido | Una instancia por espacio de trabajo para los buffers, edición, navegación, diagnósticos y autocompletado mediante LSP. |
| SDK de .NET y herramientas del frontend | Compilar, ejecutar, probar y generar artefactos. Rust invoca las herramientas del proyecto con argumentos separados y el directorio de trabajo correspondiente. |
| Cliente DAP en Rust y NetCoreDbg | Controlar la depuración de .NET. Neovim muestra la ubicación actual y los puntos de interrupción. |

El prototipo seguirá en `prototype/`. El perfil de `bin/visualvim` seguirá disponible durante la transición. EasyDotnet y nvim-dap permanecen en ese perfil. La ruta propuesta para Rust funciona sin esos plugins. El cliente DAP de Rust se validó con NetCoreDbg en la etapa 1C.

## Etapa 0 · Base disponible

- [x] Rust, Ratatui y Neovim embebido mediante MessagePack-RPC.
- [x] Edición, selección, teclado, ratón, pegado, cambio de tamaño y guardado.
- [x] Prueba de escritura y guardado en Herdr y prueba de autocompletado C# con Roslyn.
- [x] Medición inicial en pseudoterminal frente a Neovim directo.

La [guía del prototipo](prototype/README.md) explica cómo repetir las pruebas. La medición inicial cubre un archivo pequeño. Falta medir una solución con los servidores de lenguaje activos, compilación y salida continua.

## Etapa 1 · Backend .NET

### 1A · Abrir una solución y elegir qué ejecutar

- [x] Separar la raíz del espacio de trabajo de la carpeta del archivo activo. Aceptar una carpeta, una solución o un archivo de código como entrada.
- [x] Detectar `.sln`, `.slnx` y proyectos independientes. Si hay varias soluciones, mostrar un selector. Si falta el SDK, conservar la edición e indicar qué función falta.
- [x] Enumerar los proyectos con `dotnet sln … list`. Distinguir bibliotecas, aplicaciones, pruebas y frontend. Consultar propiedades evaluadas con MSBuild solo en proyectos de confianza. Si no se puede resolver un tipo, mostrarlo como desconocido.
- [x] Leer `Properties/launchSettings.json`. Mostrar proyecto, Debug/Release y perfil. Guardar únicamente la selección por solución, sin copiar secretos ni modificar el repositorio. Ignorar selecciones que hayan quedado obsoletas.
- [x] Mantener una barra compacta y un selector accesible por teclado y ratón. En un panel estrecho, priorizar el nombre del proyecto y el acceso a las acciones.

**Criterio de aceptación** — Al abrir `../BuscaTuGunpla`, aparece `BuscaTuHobby.sln` con Application, Domain, Infrastructure, WebAPI y WebUI. WebAPI se ofrece como inicio .NET con `https` y `http`. IIS Express queda fuera de los perfiles ejecutables en Linux. Cambiar a un archivo de otra capa conserva la selección. Abrir la carpeta no restaura dependencias, inicia servicios ni ejecuta migraciones.

### 1B · Compilar, ejecutar y detener

- [x] Construir un administrador de procesos en Rust. Registrar proyecto, directorio, argumentos, estado, código de salida y procesos iniciados por la sesión. Distinguir entre compilando, iniciando, en ejecución, deteniendo y finalizado.
- [x] Implementar compilación, ejecución sin depurar, reinicio y `dotnet watch`. Solicitar guardar los cambios pendientes antes de ejecutar. Mostrar la salida de compilación aunque el inicio falle.
- [x] Leer stdout y stderr sin bloquear el editor. Limitar el historial de logs. Convertir los errores con archivo y línea en entradas navegables, conservando el texto original.
- [x] Permitir detener con una señal de cierre y esperar la salida. Escalar solo sobre procesos propios si agotan el plazo. Al cerrar el IDE, comprobar que no queden procesos propios ni se detengan servicios que ya estaban activos.
- [x] Respetar SpaProxy. Si la API ya inicia Angular, no lanzar un segundo servidor. Probar también el caso de un frontend iniciado previamente desde Herdr.

**Criterio de aceptación** — Con una API de prueba sin base de datos, compilar, abrir un error, corregirlo, ejecutar y detener dos veces. Comprobar que el puerto queda libre, que la interfaz responde durante los logs y que un error de compilación impide arrancar una versión anterior.

**Validación local** — Se probó el ciclo con una API .NET 10 temporal sin SQL. SpaProxy reutilizó un servidor HTTP de prueba en Herdr y este siguió activo al detener la API. La prueba de integración con el frontend Angular y la base de BuscaTuGunpla sigue en la etapa 3.

### 1C · Depurar con F5

- [x] Hacer una prueba pequeña del cliente DAP antes de diseñar los paneles. Comparar licencia, mantenimiento y compatibilidad real con NetCoreDbg. Probar inicio, breakpoint, inspección, continuación y cierre.
- [x] Resolver el ensamblado con las propiedades del proyecto para la configuración elegida. Aplicar directorio, argumentos y variables del perfil. Validar qué comportamiento de `dotnet run` hay que reproducir al iniciar desde el depurador.
- [x] Dar a DAP el control del inicio con F5. Evitar lanzar la misma aplicación también desde el ejecutor. Al adjuntarse a un proceso externo, desconectar sin terminarlo por defecto.
- [x] Sincronizar archivo, línea y marcas de depuración mediante RPC con Neovim. Mostrar variables locales y pila de llamadas al pausar. Recuperar la vista anterior al terminar.

**Criterio de aceptación** — En una API mínima, pulsar F9 sobre un endpoint, iniciar con F5, hacer una petición, inspeccionar el parámetro, avanzar una línea, continuar y detener. Repetir sin procesos residuales. Si falla el cliente DAP, conservar la ejecución de 1B y documentar la incompatibilidad antes de cambiar de arquitectura.

**Decisión técnica** — [helix-dap](https://github.com/helix-editor/helix/blob/master/helix-dap/Cargo.toml) hereda la licencia MPL-2.0 y depende de otros módulos del workspace de Helix. [debugger-cli 0.1.3](https://docs.rs/crate/debugger-cli/0.1.3) ofrece un cliente DAP orientado a adaptadores como LLDB. No se confirmó su licencia ni su compatibilidad con NetCoreDbg en esta revisión. Se optó por mantener en VisualVim un cliente limitado a las operaciones probadas. NetCoreDbg se ejecuta como herramienta externa. El binario local 3.1.2-1 declara licencia MIT.

**Validación local** — Dos ciclos de F9, F5, inspección de un parámetro, F10, continuación y detención sobre una API .NET 10 temporal. Se comprobó también que al desconectar del PID de otra API la aplicación siguió respondiendo. El flujo con Angular y SQL real sigue pendiente de la etapa 3.

### 1D · Interfaz y navegación

- [x] Explorador derecho con vista de solución y carpetas, teclado, ratón y panel estrecho.
- [x] Pestañas vinculadas a los buffers de Neovim, indicador de modificaciones y cierre seguro.
- [x] Barra de ejecución con acciones de ejecutar, depurar, detener y reiniciar. Clic en el margen para alternar breakpoints.
- [x] Búsquedas por ruta y texto desde la raíz del proyecto mediante ripgrep.
- [x] Recargar archivos limpios y comparar cambios externos con las ediciones locales.

**Validación local** — Se desplegó WebAPI en BuscaTuHobby sin ejecutar la solución. En una API temporal se comprobó que el clic en el margen detiene la petición en el depurador. Se verificaron los botones de ejecución y la conservación del contenido local en un conflicto de edición.

## Compatibilidad nativa con Windows y Linux

El objetivo es ejecutar el mismo prototipo Rust en Windows x64 sin WSL y
en Linux x64. Mantener los lanzadores actuales del perfil Neovim durante
la transición. Validar cada paso en los dos sistemas.

1. **Compilar el editor (implementado).** En `prototype/Cargo.toml`, limitar `nix` y las
   dependencias de señales Unix a su plataforma. Extraer de `main.rs`,
   `runner.rs` y `dap.rs` las operaciones de inicio, cancelación y cierre.
   Seleccionar la implementación con `cfg(unix)` y `cfg(windows)`. Conservar
   los grupos de procesos y las señales actuales en Linux. En Windows,
   gestionar el cierre de consola y usar Job Objects para los procesos
   iniciados por VisualVim. Verificar que se restaure la terminal al salir.
2. **Abrir y guardar proyectos (implementado).** En `workspace.rs`, usar `LOCALAPPDATA`
   en Windows y conservar XDG en Linux. Probar rutas con letra de unidad,
   espacios, acentos y ambos separadores. Verificar apertura de soluciones,
   búsqueda con ripgrep, guardado y recuperación de la selección al reiniciar.
   El diagnóstico `--doctor` muestra las rutas resueltas por `tools.rs`.
   Para NetCoreDbg se respeta primero `VISUALVIM_NETCOREDBG`, luego PATH
   y después EasyDotnet según el sistema y la arquitectura.
3. **Ejecutar y depurar .NET (validado en Windows).** Probar compilación, ejecución, Hot Reload,
   breakpoint, avance y reinicio. Intentar primero el cierre ordenado y
   forzar el cierre del árbol propio solo tras agotar el plazo. Al desconectar
   una sesión adjunta, comprobar que el proceso externo sigue vivo.
4. **Automatizar la validación (implementado, pendiente de ejecución en GitHub).**
   [VisualVim](.github/workflows/prototype.yml) comprueba formato, Clippy,
   pruebas unitarias y compilación Release en Windows y Linux. Las pruebas
   compartidas utilizan la pseudoterminal de Neovim para comprobar selección,
   búsqueda, edición, cancelación de MSBuild, depuración y Hot Reload.
   Verifican la salida de los procesos y que se pueda volver a abrir el puerto.
   Linux mantiene además las pruebas de terminal en Python. Las métricas de
   CPU y memoria siguen utilizando `/proc`.

**Validación local.** En Windows x64 se verificaron la compilación
Release, las búsquedas con ripgrep, la apertura y el cierre del editor y la
persistencia de la selección entre dos sesiones con una solución temporal.
La prueba `node prototype/check_dotnet.mjs` ejecutó una API .NET 10 con
perfil de lanzamiento, comprobó F8 tras un error de compilación y verificó
la cancelación y el guardado. Con NetCoreDbg de EasyDotnet se comprobó el
breakpoint en una petición HTTP, la variable local, el avance y la respuesta
tanto con F5 como por PID. La API externa siguió activa tras desconectar.
Hot Reload conservó el PID y al cerrar el editor se pudo reutilizar el puerto.
Para Linux x64 se verificó el código con Cargo y Clippy desde Windows.
Queda pendiente ejecutar las pruebas en Linux.

**Criterio de entrega.** Desde una instalación limpia en cada sistema,
seguir `prototype/README.md` para abrir una solución, editar, guardar,
ejecutar y depurar la misma API temporal. Documentar los requisitos y
los comandos de ambos sistemas junto con el resultado de las pruebas.

## Etapa 2 · Angular y trabajo diario

- [ ] Detectar el workspace Angular y el gestor de paquetes. Respetar scripts y versiones del proyecto. Ofrecer ejecución independiente del frontend cuando corresponda.
- [ ] Configurar TypeScript y Angular Language Service bajo demanda. Probar navegación entre componente y plantilla, sugerencias HTML, diagnósticos y salto a estilos y pruebas.
- [x] Manejo de cambios externos adelantado a la etapa 1D.
- [ ] Unificar diagnósticos de edición y compilación, identificando su origen. Permitir saltar a definición, referencias, implementación y acciones rápidas.

**Criterio de aceptación** — Modificar una propiedad TypeScript, detectar un uso incorrecto en la plantilla y corregirlo. Editar después el mismo archivo desde otro panel y comprobar que se conserva el trabajo local.

## Etapa 3 · Pruebas y validación con BuscaTuGunpla

- [ ] Detectar proyectos de pruebas y distinguir `dotnet test` de ejecutables de comprobación personalizados. En BuscaTuGunpla, revisar también `tests/*Checks` fuera de la solución y los scripts de WebUI.
- [ ] Presentar resultados, duración, salida y acceso al archivo que falla. Permitir repetir la última prueba.
- [ ] Verificar en Herdr el ciclo API + Angular, cambios externos, depuración, reinicio y cierre. Repetir con panel estrecho y con la terminal redimensionándose.

**Precaución específica del proyecto** — En Development, `Program.cs` llama a `InitialiseDatabaseAsync`, que aplica migraciones y semillas. Antes de iniciar o depurar la API real, seguir la guía `docs/irion-offer-import.md` de BuscaTuGunpla, con destino SQL Server aislado y autorizado, revisión de migraciones, duplicados y respaldo. El proyecto WebUI también puede ejecutar instalaciones durante la restauración. Usar ejemplos temporales sin SQL para las pruebas automatizadas del editor.

**Criterio de aceptación** — Registrar por separado qué pasó en el ejemplo aislado y qué se validó en BuscaTuGunpla. La aceptación del flujo completo requiere una petición real desde el frontend que alcance un breakpoint en la API y pueda continuar.

## Etapa 4 · Publicación y otros lenguajes

- [ ] Generar artefactos locales en Release mediante `dotnet publish`. Verificar que el frontend compilado está incluido y que la salida arranca con una configuración de prueba. El despliegue remoto queda como decisión independiente por destino.
- [ ] Extraer las acciones comunes comprobadas con .NET y Angular. Validar la extensión con un tercer stack, por ejemplo Rust con Cargo. Conservar edición básica para carpetas sin configuración.
- [ ] Probar instalación en Linux sin depender de la ruta de compilación del prototipo. Evaluar después Windows y las diferencias de terminal y control de procesos.

## Controles propuestos

| Acción | Atajo |
|---|---|
| Compilar solución | Ctrl+Shift+B |
| Ejecutar sin depurar | Ctrl+F5 |
| Iniciar o continuar depuración | F5 |
| Detener | Shift+F5 |
| Alternar breakpoint | F9 |
| Avanzar, entrar y salir de una llamada | F10, F11, Shift+F11 |
| Ir a definición y ver referencias | F12, Shift+F12 |

Todas las acciones tendrán una alternativa en el menú. Comprobar los atajos dentro de Herdr y evitar que la aplicación capture combinaciones del multiplexor.

## Verificación entre etapas

Desde `prototype/`, ejecutar `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`, `python3 check.py`, `python3 check_selector.py`, `python3 check_navigation.py`, `python3 check_runner.py`, `python3 check_debug.py` y `python3 check_debug.py --attach`. Añadir pruebas de cada etapa con ejemplos temporales que puedan ejecutarse sin la copia local de BuscaTuGunpla.

Comparar inicio, latencia p95 de teclado a salida de terminal, memoria por proceso y CPU en reposo con la misma carga. Registrar también sesiones con Roslyn, Angular y logs activos. Investigar cualquier regresión perceptible al escribir o cambiar de panel antes de ampliar la interfaz.
