# Desarrollo y verificación de VisualVim

[Guías](README.md) · [Arquitectura](integracion-rust.md) · [Pruebas por grupo](../tests/README.md) · [Verificación](#verificación) · [Capturas](#ui-33--ajuste-visual-y-capturas)

## Alcance

Rust recibe los eventos `ext_linegrid` por MessagePack-RPC, aplica los cambios
y dibuja al recibir `flush`. Neovim controla los buffers y el autocompletado.
La interfaz reserva una fila inferior para la barra de estado. El editor embebido usa
`NVIM_APPNAME=visualvim` y funciona sin plugins personales.

Falta validar sesiones largas, pegados grandes y distintas terminales. La
integración directa de Angular sigue pendiente.

## Probar en Windows

Desde la raíz del repositorio, con Rust estable y Neovim 0.12 o posterior
en el PATH, ejecuta estos comandos en PowerShell.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\visualvim.exe README.md
```

## Probar en Linux

Desde la raíz del repositorio, con Rust estable reciente y Neovim 0.12 o posterior en el PATH, ejecuta estos comandos.

```bash
cargo build --release --locked
./target/release/visualvim README.md
```

## Instalar y distribuir

La [guía de instalación](../INSTALL.md) explica cómo verificar la suma SHA-256, instalar sin privilegios de administrador y volver a la versión anterior. El IDE necesita Neovim en el PATH. Las preferencias se guardan fuera de la instalación.

Para preparar un paquete nativo desde la raíz del repositorio, ejecuta `node tools/package.mjs` con Rust estable, Node.js 22 o posterior y `tar`. El comando compila en Release con `Cargo.lock` y genera en `target/dist/` un archivo `.tar.gz` en Linux o `.zip` en Windows, más su archivo `.sha256`. Ejecuta el comando en cada sistema de destino. No se incluyen Neovim ni las herramientas opcionales.

El paquete lleva `assets/nvim/` junto al ejecutable. VisualVim resuelve la ruta real del binario, incluso al abrirlo mediante un enlace simbólico. Si encuentra ese directorio, comprueba que los archivos requeridos coincidan con la versión integrada. Si no existe, como ocurre con `cargo install --locked --path .`, crea una carpeta temporal con el Lua y la sintaxis de C# al iniciar Neovim. La elimina al cerrar normalmente. Las paletas están compiladas dentro del binario.

## Verificación

El [flujo de GitHub Actions](../.github/workflows/ci.yml) ejecuta las
pruebas en Windows Server 2025 y Ubuntu 24.04 x64 en cada push o pull request.
También se puede iniciar desde **Actions → VisualVim → Run workflow**.
Cada sistema muestra sus propios resultados aunque el otro falle. El diagnóstico comprueba las versiones de las herramientas y ejecuta `visualvim --doctor` sobre el binario Release. Cada grupo de pruebas tiene un paso propio. Si falla un caso, el registro muestra el comando individual para reproducirlo.

La matriz usa Rust estable con rustfmt y Clippy, Node.js 24 y el SDK .NET 10.
El [instalador de CI](../.github/scripts/ci-tools.ps1) descarga Neovim,
ripgrep y NetCoreDbg en el directorio temporal del agente y verifica cada
archivo con SHA-256 antes de extraerlo. Los ejecutables quedan disponibles
durante ese trabajo. No hace falta instalar EasyDotnet ni Roslyn para las pruebas.

Para reproducir los controles con las herramientas locales, desde la raíz del repositorio ejecuta estos comandos.

```bash
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
node tests/run.mjs
```

El [ejecutor de integración](../tests/README.md) selecciona los casos de la plataforma. Usa `node tests/run.mjs --list` para ver los comandos individuales o `node tests/run.mjs editor workspace` para comprobar solo esos grupos. Roslyn y Lazygit reales se prueban por separado cuando están instalados.

```bash
node tests/workspace/check_search.mjs --roslyn
node tests/integrations/check_lazygit.mjs --real
```

Las pruebas utilizan Node.js 22 o posterior sin paquetes adicionales y
la pseudoterminal de Neovim. Trabajan con proyectos y preferencias temporales.
`check_editor.mjs` comprueba que una solución conserva el proyecto, el perfil
y la configuración tras reiniciar. Con ripgrep prueba las búsquedas por nombre
y texto, el salto a la línea encontrada y el guardado de una edición.

La prueba `check_completion.mjs` verifica la pestaña de C#, las llamadas
dentro y fuera de cadenas y comentarios, la selección, la cancelación y la
inserción del texto sugerido. Usa un archivo sin proyecto para probar el
completado local incluso cuando Roslyn está instalado.

La prueba `check_shell.mjs` inicia el intérprete en una carpeta temporal,
ejecuta comandos, comprueba el cambio de tamaño y de foco y verifica el
cierre del proceso al salir de la sesión y del editor.

`check_dotnet.mjs` necesita NetCoreDbg,
un SDK capaz de compilar `net10.0` y el runtime de ASP.NET Core 10.
Necesita permisos para depurar procesos propios y abrir un puerto local.
Crea una API temporal con fuentes externas de NuGet desactivadas y usa
el ejecutable Release dentro de la pseudoterminal de Neovim.

Cancela una compilación y comprueba que el proceso iniciado por MSBuild termine.
También comprueba el perfil, el reinicio, un error de compilación, F8 y la
confirmación de guardado. Prueba F5 y la conexión por PID con F9, inspección de variables y
F10. Verifica que la API adjunta sobreviva a la desconexión, que Hot Reload
cambie la respuesta HTTP sin cambiar el PID y que el editor libere el puerto
al salir. En Windows, un carácter de consola que llegue con una codificación
distinta de UTF-8 puede aparecer como `�` en el panel de salida.

El grupo `node tests/run.mjs linux` incluye los siguientes casos. También se pueden ejecutar por separado desde la raíz.

```bash
python3 tests/linux/check_terminal.py
python3 tests/linux/check_selector.py
python3 tests/linux/check_navigation.py
python3 tests/linux/check_runner.py
python3 tests/linux/check_debug.py
python3 tests/linux/check_debug.py --attach
```

La prueba de edición usa Python 3, una pseudoterminal y `/proc` en Linux. Prueba cambios de
modo, redimensionamiento, clic, pegado y guardado en un archivo temporal.
Compara con Neovim directo usando la misma configuración Lua. Mide 60 teclas
hasta observar el carácter en la salida de la pseudoterminal. El arranque
se mide hasta detectar la barra de Rust o el texto inicial en Neovim. La
negociación de terminal puede afectar de manera distinta a ambos procesos.

El RSS se muestra en KiB, primero para Rust y después para su hijo Neovim.
Puede incluir páginas compartidas. La CPU se estima durante dos segundos
de reposo con la resolución del contador del sistema. La prueba no mide el
refresco del monitor, Herdr, Roslyn ni el rendimiento en soluciones grandes.

La segunda prueba abre dos soluciones temporales, cambia la selección, reinicia
sin el SDK en el PATH y verifica el acceso con el ratón y el cambio de tamaño.

La prueba de navegación utiliza ripgrep y dos archivos temporales. Verifica el árbol,
las búsquedas, las pestañas y la comparación de cambios externos.

La prueba del ejecutor requiere el SDK y el runtime ASP.NET Core de .NET 10, acceso
a sockets locales y un puerto libre en loopback. Crea una API temporal sin SQL
ni fuentes externas de NuGet. Comprueba F8, cancelación y guardado, ejecución
con perfil, escritura durante logs, reinicio, detención, bloqueo del binario
anterior si falla la compilación, Hot Reload y liberación del puerto al cerrar.

Las dos últimas pruebas requieren NetCoreDbg y permisos locales de depuración.
La primera crea dos sesiones y comprueba un parámetro, el resultado de un paso,
la respuesta HTTP, el PID y el puerto. La segunda inicia otra API temporal,
se adjunta a su PID, alcanza el breakpoint, se desconecta y verifica otra
petición antes de cerrar la API de prueba.

## Cómo modificar el tema

1. El tema clásico **Visual Studio oscuro** se define en [visualstudio.json](../assets/colors/visualstudio.json). Toma los
   colores de editor, sintaxis y controles de los recursos `EditorColors.pkgdef`
   y `Theme.Dark.pkgdef` de Visual Studio Community 2026 y los adapta a la terminal.
   En [src/ui/theme/mod.rs](../src/ui/theme/mod.rs), `Palette` define los colores de
   `DARK`, `LIGHT` y `HIGH_CONTRAST`. `Theme::new` construye los estilos
   por función para las barras, paneles, controles y estados de interacción.
2. Cada control usa un estilo de `ui::theme()`. Para añadir un grupo del editor,
   asócialo a un estilo en `Theme::editor_highlights`. Al arrancar, Rust envía
   los grupos como JSON a Neovim mediante `VISUALVIM_COLORS`. El archivo
   [init.lua](../assets/nvim/init.lua) aplica los atributos y elimina esa variable del entorno.
3. Tras editar los valores RGB en Rust o el JSON compartido, recompila
   y reinicia el IDE. Ejecuta `cargo test --locked` para verificar
   contraste y estados. Con la compilación de lanzamiento actualizada,
   `node tests/editor/check_editor.mjs` consulta los grupos cargados en Neovim.

El selector de temas guarda la preferencia del IDE.

Las pruebas de la paleta exigen un contraste mínimo de 4,5 a 1 en las
combinaciones de texto verificadas de los temas oscuros y Claro y de 7 a 1 en Alto
contraste. Los colores de sintaxis propios de cada lenguaje quedan fuera
de esa medición.

## Historial de revisión visual

Estas imágenes documentan etapas anteriores. Los controles actuales se describen en el [manual](manual.md).

[Vista previa del árbol con foco](ui-1.png)

[Vista previa del proyecto y de una pausa en un proceso externo](ui-2.png)

[Vista previa de las pestañas y de la lista de documentos](ui-3.png)

[Vista previa de Problemas y del filtro de avisos a 80 columnas](ui-4.png)

[Vista previa de la pila y de las variables después de F10](ui-5.png)

[Ver Inicio, el menú de tareas y la vista previa de búsqueda](ui-6.png)

[Estados del botón Compilar](ui-7.png) ·
[Estados con NO_COLOR](ui-7-mono.png)

[Ver cambios de foco](ui-8.png) ·
[Ver con NO_COLOR](ui-8-mono.png)

[Ver selección, búsqueda y pausa](ui-9.png) ·
[Ver con NO_COLOR](ui-9-mono.png)

[Ver Visual Studio oscuro y el selector](visualstudio.png)

## Validación visual en terminal

[Ver las cuatro capturas de Windows](ui-11.png)

| Tamaño | Aspecto revisado |
| --- | --- |
| 52 × 12 | F6 conserva la barra inferior de foco y permite recorrer las acciones. |
| 80 × 24 | El árbol flotante recibe los clics en su área. Los enlaces de Inicio se ajustan al espacio restante. |
| 100 × 30 | El explorador queda anclado. Las consultas largas muestran el final y el cursor. |
| 140 × 40 | F7 muestra resultados y vista previa con el archivo y la línea de cada coincidencia. |

En F3, F6 y F7, los puntos suspensivos iniciales indican texto fuera de
la vista. La consulta permanece completa y se respetan los caracteres
anchos y las marcas combinadas. Si no hay coincidencias, el pie del diálogo
ofrece volver con Esc y oculta las acciones que requieren una fila.

La prueba [check_ui.mjs](../tests/ui/check_ui.mjs) incluye también 164 × 38. Recorre
cinco temas y dos modos de color en cada tamaño en una pseudoterminal. Comprueba texto,
posición del foco, respuestas a clics y teclas, y secuencias de color de
la selección. Las capturas representan la salida de ConPTY y se revisan
visualmente por separado. Cada emulador de terminal puede mostrar fuentes
y glifos distintos.

`node tests/ui/check_ui.mjs` comprueba los cambios de tamaño en la misma sesión con
un documento modificado, el retorno del explorador y el clic en el buscador.
Usa ConPTY en Windows y una pseudoterminal en Linux. Repite la secuencia
con RGB y con `NO_COLOR=1`. La fuente, el tamaño en píxeles y la barra de
título dependen del emulador de terminal.

## UI-33 · Ajuste visual y capturas

[Comparar las tres vistas con la referencia](ui-33/index.html).
Abre el HTML localmente en un navegador para cambiar de tamaño y versión.

| Terminal | Antes | Después | Qué comprobar |
|---|---|---|---|
| 164 × 38 | [Inicial](ui-33/antes/164x38.png) | [Ajustada](ui-33/despues/164x38.png) | El asterisco aparece durante el completado. El mapa usa un tono más discreto. |
| 80 × 24 | [Inicial](ui-33/antes/80x24.png) | [Ajustada](ui-33/despues/80x24.png) | El buscador deja espacio para el perfil. La barra conserva la codificación y el fin de línea. |
| 52 × 12 sin color | [Inicial](ui-33/antes/52x12.png) | [Ajustada](ui-33/despues/52x12.png) | Las sugerencias ocupan las filas del borde. La posición del cursor se expresa como línea y columna, por ejemplo `13:26`. |

El foco y el modo tienen espacio reservado. Al reducir el ancho se abrevia
la posición. El formato del archivo tiene prioridad
sobre la sangría. En la cabecera se acorta el buscador y se omite «Sin perfil»
si hace falta espacio. Para ver los datos completos del destino, pulsa F2.

**Reproducir en Linux.** Desde la raíz del repositorio, compila con
`cargo build --release --locked` y ejecuta `node tools/visual/capture.mjs`.
Las nuevas capturas quedan en `target/ui-33/`. Puedes indicar otra carpeta
como argumento. Se requieren Node.js 22 o posterior, Neovim, Git, el SDK
de .NET 10, un compilador de C, libvterm con cabeceras y `rsvg-convert`.
Para reproducir la tipografía, instala JetBrainsMono Nerd Font.

La prueba crea una solución temporal y la compila en los tres tamaños de UI-33 y también en 100 × 30 y 140 × 40.
En la vista amplia también captura el inicio y la terminal al solicitarla.
Usa el completado local para mantener las mismas sugerencias en cada tamaño.
La prueba de Roslyn se ejecuta por separado. El renderizador reproduce la
salida de la PTY con libvterm y dibuja un cursor vertical en la posición
registrada. Los colores sin configurar, la forma del cursor y los glifos
pueden variar según el emulador. Las capturas iniciales documentan el
estado local de UI-32 antes de los cambios.
