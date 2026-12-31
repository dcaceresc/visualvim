# VisualVim · Manual del IDE

VisualVim usa Rust y Ratatui para la interfaz de terminal y Neovim embebido para la edición.

## Migración desde el prototipo

Al abrir el IDE, VisualVim busca `visualvim-poc` junto a la nueva carpeta de estado `visualvim`. En Linux usa `$XDG_STATE_HOME` o, en su defecto, `~/.local/state`. En Windows usa `%LOCALAPPDATA%`. El diagnóstico `visualvim --doctor` muestra la ruta del destino sin iniciar la migración.

| Datos | Ubicación en la carpeta de estado |
|---|---|
| Tema y distribución | `theme` y `layout.json` |
| Opciones | `settings.json` |
| Selección de proyecto y perfil | `selections/` |
| Pestañas, grupos y cursores | `sessions/` |
| Borradores con cambios pendientes | `recovery/` |

El IDE conserva los originales y copia únicamente los archivos que faltan. Si ambas carpetas contienen el mismo archivo, prevalece la versión de `visualvim`. El editor arranca con la configuración Lua de VisualVim y omite los plugins personales. Los registros, cachés y archivos de intercambio del prototipo permanecen en su ubicación anterior.

Las preferencias y sesiones se importan una sola vez. Si desactivaste la restauración o la recuperación, se aplaza la importación correspondiente hasta que la habilites y vuelvas a abrir el IDE. Esto también se aplica a `VISUALVIM_NO_SESSION` y `VISUALVIM_NO_RECOVERY`. Los borradores en uso se vuelven a comprobar en el siguiente inicio. Los marcadores `.migrated-poc-*` evitan recuperar de nuevo una copia ya descartada.

Los borradores contienen texto sin cifrar. Descartar una copia en el IDE deja intacto el respaldo del prototipo.

## UI-1 · Contraste y foco

El extremo izquierdo de la barra inferior indica el modo de edición o el panel activo. Con F1 puedes
pasar al árbol y con Esc volver al editor. La cabecera activa lleva `>` y la
selección ocupa toda la fila. En el árbol, `•` identifica el archivo abierto.
El depurador usa `○` para puntos pendientes, `●` para confirmados y `▶` para la línea en pausa.

La paleta activa de `src/ui/theme/mod.rs` se comparte con Neovim. Para usar los colores
predeterminados de la terminal, define `NO_COLOR=1` al iniciar VisualVim.
La selección conserva el vídeo inverso y las marcas de foco siguen visibles.

[Vista previa del árbol con foco](ui-1.png)

## UI-2 · Acciones según la sesión

La barra superior reúne el destino, el estado y las acciones. F2 permite
seleccionar el próximo destino. Mientras haya una tarea activa, la barra
sigue mostrando el destino con el que arrancó.

| Estado | Acciones disponibles en la barra |
|---|---|
| Listo | Menús, búsqueda y selector de proyecto |
| Compilando | Cancelar |
| En ejecución, Hot Reload o depurando | Detener y Reiniciar |
| En pausa | F5 Continuar, F10 Avanzar, F11 Entrar y Mayús+F11 Salir |
| Adjunto a un PID | Desconectar conserva el proceso externo, incluso en pausa |

La barra inferior indica el modo a la izquierda con texto en negrita y un fondo
distinto para NORMAL, INSERT, VISUAL, REPLACE y COMMAND. Al cambiar de panel
indica dónde está el foco. A la derecha se agrupan la rama y la versión de .NET.
Si hay espacio, también aparece la solución, el resultado o la causa de la pausa. F6 muestra las acciones disponibles aunque la terminal sea estrecha.

[Vista previa del proyecto y de una pausa en un proceso externo](ui-2.png)

## UI-14 · Barra superior y búsqueda

**Alt+M** abre Archivo. Usa ← y → para cambiar de menú, ↑ y ↓ para elegir
una acción, Enter para ejecutarla y Esc para volver. También puedes hacer
clic en una cabecera y luego en una opción. Por debajo de 100 columnas,
**Menú** reúne los nueve grupos. Durante una tarea, los controles de ejecución
ocupan la barra y Alt+M sigue disponible.

- **Archivo** permite crear y abrir proyectos, abrir carpetas y archivos, guardar y salir.
- **Editar** permite buscar archivos o texto. **Ctrl+P**, F3 o un clic en
  el buscador filtran por nombre o ruta. F7 busca dentro de los archivos.
  Usa Tab para pasar a símbolos y comandos sin perder la consulta.
- **Ver** da acceso al explorador, a Salida, a Terminal y a Problemas.
- **Git** abre Lazygit y las consultas de GitHub. La rama aparece en la
  barra inferior y permite abrir Lazygit con un clic. Un asterisco indica cambios locales en la
  carpeta abierta. Se actualiza al iniciar, guardar o salir de Lazygit.
- **Compilar** y **Depurar** muestran las acciones disponibles para la sesión.
- **Herramientas** abre las tareas .NET y el selector de tema. **Ayuda**
  muestra los atajos del panel activo.

Pulsa F2 o haz clic en VisualVim o en el destino para cambiar de proyecto,
perfil o configuración.

### Menú Archivo

Abre **Archivo** con **Alt+M**. En **Nuevo** y **Abrir**, pulsa Enter o haz
clic para desplegar el submenú. Esc o ← vuelve al nivel anterior.

| Acción | Atajo |
|---|---|
| Nuevo → Proyecto o solución | Ctrl+Mayús+N |
| Abrir → Proyecto o solución | Ctrl+Mayús+O |
| Abrir → Carpeta | Ctrl+Mayús+Alt+O |
| Abrir → Archivo | Ctrl+O |
| Guardar | Ctrl+S |
| Guardar como… | Desde el menú |
| Guardar todo | Ctrl+Mayús+S |
| Salir | Alt+F4 |

Para crear un proyecto .NET, elige con Tab entre consola, biblioteca, API web
y solución vacía. Escribe el nombre de una carpeta nueva y pulsa Enter.
VisualVim ejecuta `dotnet new` sin restaurar paquetes y abre la nueva carpeta.
Al cambiar de espacio de trabajo se reinicia la terminal integrada. Guarda
los documentos y detén las tareas antes del cambio. Elige **Abrir → Archivo**
para añadir una pestaña al espacio actual.

En el gestor integrado, escribe una ruta o usa ↑/↓ y Enter para explorar.
Retroceso con la entrada vacía sube un nivel. En **Abrir → Carpeta**, pulsa
Enter sin selección para abrir la carpeta actual. **Guardar como** y el
primer guardado de documentos sin nombre usan el selector del sistema
(Zenity o GTK 4 con PyGObject en Linux, PowerShell con Windows Forms en Windows).
Sin entorno gráfico se usa el gestor integrado. Para elegirlo siempre,
define `VISUALVIM_TUI_FILES=1`.

Algunas terminales no distinguen Ctrl de Ctrl+Mayús y algunos escritorios
capturan Alt+F4. Puedes usar el menú o buscar la acción en Comandos con
Ctrl+P y Mayús+Tab.

## UI-3 · Pestañas y explorador de soluciones

Los archivos de igual nombre muestran la parte de la ruta que los distingue,
como `Api/Program.cs` y `Worker/Program.cs`. La pestaña activa lleva `>`.
Cuando faltan columnas, **+N** indica cuántos documentos quedan ocultos.
Haz clic en el contador o pulsa **Alt+O** para ver todos los documentos.
Usa ↑, ↓ y Enter para elegir uno, o Esc para volver sin cambiar de archivo.
En la lista, `•` indica el documento activo, `*` los cambios sin guardar y
`!` un conflicto con el disco. Los avisos aparecen en la barra inferior.

[Vista previa de las pestañas y de la lista de documentos](ui-3.png)

## UI-4 · Problemas y salida

Al detectar un error de compilación, VisualVim muestra **Problemas** sin
quitar el foco al editor. Pulsa **F6** y luego **m** para abrir la lista en
cualquier momento, incluso si solo hay advertencias.

| Control | Acción |
|---|---|
| F4 | Enfocar la salida o el inspector. Si tiene el foco, ocultar el panel |
| Tab con el panel enfocado | Alternar Problemas y Salida conservando la selección de cada vista |
| `f` en Problemas | Alternar Todos, Errores y Avisos |
| ↑, ↓, Inicio y Fin | Seleccionar un diagnóstico y ver su ruta |
| Enter o clic en una fila | Abrir el archivo en la línea y columna indicadas |
| F8 | Ir al siguiente diagnóstico con ubicación dentro del filtro actual |
| Esc | Volver al editor |

Los errores (`×`) preceden a las advertencias (`!`). Los contadores muestran
los totales antes del filtro. La lista agrupa las repeticiones de MSBuild y
conserva hasta 2000 diagnósticos distintos por tarea. Una nueva ejecución
reinicia la lista. Durante Hot Reload, los avisos se acumulan en la misma tarea.

El lector reconoce mensajes con código de MSBuild en español e inglés.
Los mensajes sin ubicación navegable se pueden leer en el panel. Consulta
**Salida** para ver el registro original, incluidos los mensajes que el
lector no reconozca. Durante una pausa, Tab recorre Variables, Pila y Salida.

[Vista previa de Problemas y del filtro de avisos a 80 columnas](ui-4.png)

## UI-5 · Inspección durante una pausa

Pulsa **F4** para enfocar el panel y **Tab** para recorrer Variables, Pila y
Salida. También puedes hacer clic en cada cabecera. Desde 80 columnas se ven
las variables y la pila en paralelo. En una terminal más estrecha la vista
activa ocupa el ancho disponible.

| Control | Acción |
|---|---|
| ← y → | Pasar a Variables o Pila |
| ↑, ↓, j, k, Inicio y Fin | Recorrer la lista enfocada |
| Rueda | Desplazar la lista bajo el puntero |
| Enter o clic en un marco con archivo local | Abrir la línea del marco y consultar sus variables |
| Esc | Volver al editor sin reanudar la ejecución |

El indicador `•` identifica el marco inspeccionado. El depurador conserva la
posición de ejecución `▶` al consultar otra llamada. Cada lista mantiene su
propio desplazamiento. Al elegir otro marco se vuelve al comienzo de sus
variables. Los marcos sin archivo disponible aparecen atenuados.

[Vista previa de la pila y de las variables después de F10](ui-5.png)

## UI-6 · Inicio, ayuda y comandos

Si abres una carpeta, un proyecto o una solución, **Inicio** muestra la
ruta y accesos que puedes pulsar con el ratón. Pulsa `i` para escribir en un
documento nuevo. Si pasas un archivo a VisualVim, se abre directamente.

| Control | Acción |
|---|---|
| Alt+H | Consultar los atajos del panel activo. Esc cierra la ayuda y recupera el foco anterior. |
| F2 | Elegir el proyecto de inicio. Usa ↓ para llegar a los perfiles y Enter para activar uno. |
| F3 / F7 | Buscar archivos o texto y recorrer resultados con ↑ y ↓. Enter abre y Esc cancela. |
| F6 y después `/` | Filtrar las tareas disponibles por nombre. Por ejemplo, escribe `hot` y pulsa Enter para iniciar Hot Reload. |
| Alt+G | Abrir Lazygit. Usa `q` para volver. |

F6 agrupa las tareas de compilación y ejecución, depuración y diagnóstico.
Con el filtro activo, Esc lo limpia y otra pulsación cierra el menú. Siguen
disponibles los atajos directos, como F6 seguido de `w` para Hot Reload.

F3 y F7 muestran la carpeta de búsqueda y el recuento de resultados.
En terminales de al menos 88 columnas y 8 filas hay una vista previa del
contenido en disco. La lectura se limita a los primeros 512 KiB del archivo
y omite los binarios. La vista previa no abre el documento en Neovim.

Alt+G requiere Git y Lazygit en el PATH. Ambos son opcionales.

[Ver Inicio, el menú de tareas y la vista previa de búsqueda](ui-6.png)

## UI-7 · Botones y enlaces de Inicio

Los botones de la barra superior y los enlaces de Inicio se
subrayan al pasar el puntero si la terminal informa del movimiento. Al
presionar el botón izquierdo se resalta toda la zona. La acción se ejecuta
al soltar dentro del mismo control. Arrastrar fuera cancela el clic aunque
el puntero vuelva a entrar. También se cancela al redimensionar, al recibir
un aviso de pérdida de foco o al cambiar la fase de ejecución.

Los atajos siguen disponibles sin ratón. Con `NO_COLOR=1` se mantienen el
subrayado y el vídeo inverso durante la pulsación.

[Estados del botón Compilar](ui-7.png) ·
[Estados con NO_COLOR](ui-7-mono.png)

## UI-8 · Foco, selección y pestañas

La pestaña o cabecera que recibe el teclado lleva `>` y subrayado. Al cambiar
de panel, `•` identifica la pestaña activa sin desplazar su título ni el cierre.
La barra inferior indica el destino del teclado en negrita.

La fila seleccionada lleva `>` y fondo celeste, o vídeo inverso con
`NO_COLOR=1`. En el árbol, `•` marca el archivo abierto y `·` recuerda la
última fila recorrida cuando vuelves al editor con Esc. Pulsa F1 para
retomar la navegación. Problemas, Salida, Variables y Pila usan la misma
distinción entre fila seleccionada y posición conservada.

En F6 las categorías tienen fondo neutro. Si el filtro no devuelve tareas,
«Sin coincidencias» aparece sin marca de selección. En áreas menores de
26 columnas o 5 filas útiles, Inicio muestra una pista compacta para escribir.

[Ver cambios de foco](ui-8.png) ·
[Ver con NO_COLOR](ui-8-mono.png)

## UI-9 · Tema compartido con Neovim

La selección visual y el elemento elegido del menú de completado usan el
mismo color que las filas seleccionadas. En una búsqueda con `:set hlsearch`,
la coincidencia actual aparece subrayada y las demás en un color distinto. El subrayado
permite distinguirlas también con `NO_COLOR=1`. La línea de pausa conserva
los colores de sintaxis de Neovim sobre un fondo cálido.

[Ver selección, búsqueda y pausa](ui-9.png) ·
[Ver con NO_COLOR](ui-9-mono.png)

### Cómo modificar el tema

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

## UI-10 · Selector de tema

Pulsa **Alt+T** desde el editor, el árbol o un panel, o elige **Elegir tema
de color** en Inicio. Cierra antes cualquier otro diálogo.

| Acción | Resultado |
| --- | --- |
| ↑ / ↓ o k / j | Previsualizar Visual Studio TUI, Claro, Alto contraste, VisualVim oscuro o Visual Studio oscuro |
| Enter o clic sobre una fila | Aplicar y guardar para todos los proyectos |
| Esc o Alt+T | Volver al tema que tenía la marca `•` al abrir el selector |

El cambio se aplica sin reiniciar. Neovim ajusta su opción `background`
antes de recibir los estilos compartidos. Con `NO_COLOR=1` puedes guardar
una preferencia para el siguiente inicio con color. Durante esa sesión
se conservan los colores predeterminados de la terminal.

La preferencia se guarda en `%LOCALAPPDATA%\visualvim\theme` en Windows
y en `$XDG_STATE_HOME/visualvim/theme` en Linux. Si no se define
`XDG_STATE_HOME`, se usa `~/.local/state/visualvim/theme`. Si el archivo
falta o el valor es desconocido, se usa Visual Studio TUI. Las preferencias
anteriores con valor `dark` mantienen VisualVim oscuro. Si falla la escritura, la
barra inferior avisa y el tema sigue activo durante la sesión.

Las pruebas de la paleta exigen un contraste mínimo de 4,5 a 1 en las
combinaciones de texto verificadas de los temas oscuros y Claro y de 7 a 1 en Alto
contraste. Los colores de sintaxis propios de cada lenguaje quedan fuera
de esa medición.

[Ver Visual Studio oscuro y el selector](visualstudio.png)

## UI-11 · Validación visual en terminal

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

La prueba [check_ui.mjs](../tests/ui/check_ui.mjs) recorre los cuatro tamaños, los
cinco temas y dos modos de color en una pseudoterminal. Comprueba texto,
posición del foco, respuestas a clics y teclas, y secuencias de color de
la selección. Las capturas representan la salida de ConPTY y se revisan
visualmente por separado. Cada emulador de terminal puede mostrar fuentes
y glifos distintos.

En la validación local de UI-13 pasaron los 40 casos en Windows. Para
Linux se verificaron el código y los objetivos de prueba con `cargo check`
y Clippy para `x86_64-unknown-linux-gnu`. La ejecución nativa en Linux
queda pendiente. El flujo de integración incluye la prueba en Ubuntu y Windows.

## Instalar y distribuir

La [guía de instalación](../INSTALL.md) explica cómo verificar la suma SHA-256, instalar sin privilegios de administrador y volver a la versión anterior. El IDE necesita Neovim en el PATH. Las preferencias se guardan fuera de la instalación.

Para preparar un paquete nativo desde la raíz del repositorio, ejecuta `node tools/package.mjs` con Rust estable, Node.js 22 o posterior y `tar`. El comando compila en Release con `Cargo.lock` y genera en `target/dist/` un archivo `.tar.gz` en Linux o `.zip` en Windows, más su archivo `.sha256`. Ejecuta el comando en cada sistema de destino. No se incluyen Neovim ni las herramientas opcionales.

El paquete lleva `assets/nvim/` junto al ejecutable. VisualVim resuelve la ruta real del binario, incluso al abrirlo mediante un enlace simbólico. Si encuentra ese directorio, comprueba que los archivos requeridos coincidan con la versión integrada. Si no existe, como ocurre con `cargo install --locked --path .`, crea una carpeta temporal con el Lua y la sintaxis de C# al iniciar Neovim. La elimina al cerrar normalmente. Las paletas están compiladas dentro del binario.

## Probar en Windows

Desde la raíz del repositorio, con Rust estable y Neovim 0.12 o posterior
en el PATH, ejecuta en PowerShell:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\visualvim.exe README.md
```

Se comprobó el arranque y la salida con Rust GNU x64 y Neovim 0.13.
Las preferencias se guardan en `%LOCALAPPDATA%\visualvim\selections`.
El ejecutor usa Job Objects para detener los procesos que inicia. Se probó
con una API temporal de .NET 10 y NetCoreDbg incluido en EasyDotnet.
Para indicar la ruta a `netcoredbg.exe` usa `VISUALVIM_NETCOREDBG`.

## Probar en Linux

Desde la raíz del repositorio, con Rust estable reciente y Neovim 0.12 o posterior en el PATH:

```bash
cargo build --release --locked
./target/release/visualvim README.md
```

El argumento puede ser una carpeta, una solución, un proyecto o un archivo existente. Sin argumento se
usa el directorio actual. Para probar desde Herdr, ejecuta el binario en un
panel como cualquier aplicación de terminal. Puedes mover el paquete completo o usar el binario autónomo sin conservar el repositorio.

- Usa `i` para escribir, `Esc` para volver al modo normal y `v` para seleccionar.
- Abre otro archivo con `:edit ruta` y cambia de buffer con `:bnext`.
- Guarda con `:w` o `Ctrl+S` si la terminal lo permite. Sal con `:q` o guarda y sal con `:wq`.
- Para C# abre un archivo de un proyecto restaurado con el SDK de .NET y
  `roslyn-language-server` disponible en el PATH o en `~/.dotnet/tools`.
  Al escribir `System.Console.` deberían aparecer los miembros. Usa `Ctrl+Espacio`
  para pedir sugerencias, `Ctrl+N` para avanzar, `Ctrl+Y` para aceptar y
  `F12` en modo normal para ir a la definición.

## UI-16 · Editor y sugerencias

La pestaña activa indica el lenguaje detectado por Neovim, por ejemplo
`Program.cs [C#]`. Si queda poco espacio, el nombre y las acciones de
comparar y cerrar tienen prioridad. La [paleta TUI](../assets/colors/visualstudio-tui.json)
distingue el número de línea actual, las llamadas de C#, los paréntesis
emparejados y las coincidencias del menú.

En modo inserción, el menú flotante sigue al cursor y muestra hasta ocho
opciones a la vez. El icono `◇` identifica funciones o métodos.

| Acción | Teclas |
|---|---|
| Pedir sugerencias | Ctrl+Espacio o Alt+/ |
| Siguiente o anterior | Ctrl+N o Ctrl+P |
| Aceptar | Ctrl+Y o Enter con una opción seleccionada |
| Descartar y conservar el texto escrito | Ctrl+E |

Con Roslyn conectado, las sugerencias proceden del servidor de C#. Sin
servidor, al escribir tres caracteres de un identificador se ofrecen
coincidencias de las 200 líneas anteriores y posteriores del mismo archivo.
Se marcan como `local`. La búsqueda local reconoce nombres ASCII y omite
líneas de más de 4096 bytes. Para resolver miembros de tipos y navegar a
definiciones se necesita Roslyn. En otros lenguajes el atajo manual usa el
completado de palabras de Neovim cuando no hay servidor.

## Comprobar las herramientas

Desde la raíz del repositorio, ejecuta `.\target\release\visualvim.exe --doctor`
en Windows o `./target/release/visualvim --doctor` en Linux. Muestra
las rutas detectadas, el origen de los recursos y el directorio de preferencias sin abrir el editor,
ejecutar las herramientas ni instalar paquetes. Solo Neovim es obligatorio
para abrir el editor. Este diagnóstico no valida las versiones.

VisualVim busca `nvim`, `rg` y `dotnet` en los directorios absolutos del PATH.
Para Roslyn también revisa `.dotnet/tools` dentro de `DOTNET_CLI_HOME` y de
la carpeta del usuario. En Windows busca los ejecutables con extensión `.exe`.
Si falta Roslyn, puedes instalarlo con un SDK de .NET 10 o posterior y volver
a abrir el editor.

```sh
dotnet tool install --global roslyn-language-server --prerelease
```

## Explorar, buscar y editar

Al abrir una solución, el panel izquierdo muestra sus proyectos. Pulsa sobre una
carpeta para desplegarla y sobre un archivo para abrirlo. Haz clic en el título
del árbol para cambiar entre proyectos y carpetas. El botón × del árbol lo
oculta. A partir de 100 columnas el explorador se acopla a la izquierda y deja
al menos 76 columnas para el editor, incluidos sus bordes. Con menos espacio, F1 lo superpone y Esc
lo oculta. Al cambiar de documento se despliega su ruta en el árbol visible.

La distribución de UI-12 sigue [la referencia visual](../UI.jpeg). El explorador
ocupa aproximadamente el 23 % del ancho. Al iniciar, el editor aprovecha
toda la altura disponible. La franja inferior se abre con F4 o Alt+J y
reserva inicialmente un cuarto de la altura. F6 seguido de `o` permite
ocultarla o mostrar la salida.

**UI-13 · Visual Studio TUI** es el tema inicial del IDE. Usa un fondo
azul casi negro, resalta la línea del cursor y aplica un degradado al archivo
activo del árbol. Al enfocar el árbol, el degradado sigue la selección y el
punto identifica el archivo abierto. Desde 100 columnas y 24 filas se muestran
marcos redondeados con el foco en violeta. En terminales más pequeñas se
reserva ese espacio para el contenido. Con `NO_COLOR=1`, el foco se distingue
por el marcador `>` y la negrita. Alt+T permite recuperar el tema clásico.

### UI-15 · Explorador de soluciones

El árbol distingue proyectos (`◇`), carpetas abiertas y cerradas (`▾` y
`▸`) y tipos de archivo como `C#`, `F#`, `{}` y `MD`. Las guías verticales
marcan la jerarquía. Las etiquetas largas se recortan por el centro para
mantener visible la extensión.

Pulsa **F1** y selecciona un proyecto o uno de sus archivos. Cuando el
catálogo contiene proyectos aparecen dos botones al pie del explorador.

- **Dependencias** (`d`) muestra referencias a proyectos, ensamblados,
  frameworks y analizadores.
- **NuGet** (`n`) muestra las entradas `PackageReference` con `Include`
  o `Update` y la versión cuando se declara en esa entrada.

Pulsa **Enter** o haz clic en una referencia para abrir su declaración.
**Esc** o **←** vuelve al árbol. Puedes alternar las dos vistas con `d` y
`n`. Las vistas leen el XML guardado en disco, sin evaluar condiciones ni
importaciones de MSBuild. No resuelven dependencias transitivas, consultan
repositorios de paquetes ni instalan paquetes.

| Acción | Control |
|---|---|
| Abrir o enfocar el árbol | F1 |
| Ocultar el árbol con el foco dentro | F1 |
| Navegar y abrir | ↑, ↓ y Enter |
| Subir al directorio padre o contraer | ← o Retroceso |
| Alternar solución y carpetas | Tab dentro del árbol |
| Consultar dependencias o paquetes NuGet | d o n dentro del árbol |
| Abrir la terminal o volver al editor | Alt+J |
| Volver al editor o cerrar una búsqueda | Esc |
| Buscar por nombre o ruta | F3 o Ctrl+P |
| Buscar texto literal | F7 |
| Cambiar de pestaña | Clic, rueda sobre la barra o Ctrl+RePág y Ctrl+AvPág |
| Mostrar todos los documentos | Alt+O o clic en +N |
| Cerrar un archivo guardado | × en la pestaña |
| Alternar un breakpoint | Clic a la izquierda del número de línea o F9 |

Para ambas búsquedas instala ripgrep (`rg`). Se consulta el contenido en disco
desde la raíz del espacio de trabajo. Usa ↑, ↓ y Enter o haz clic en un resultado.
Se muestran hasta 200 resultados por consulta. El árbol y la búsqueda omiten
carpetas generadas como `bin`, `obj`, `node_modules`, `dist` y `target`.

El asterisco indica cambios pendientes. La × conserva abierta una pestaña sin
guardar. En modo normal se comprueban los archivos abiertos cada segundo.
Si otro proceso modifica un archivo sin cambios locales, Neovim lo recarga.
Si también lo editaste, pulsa **! Comparar** para comparar tu versión a la izquierda
con la de disco a la derecha. Pulsa `q` en la copia de disco para volver.
La comparación también se abre con `:CompararDisco`. Revisa el resultado antes
de guardar. La herramienta no fusiona las versiones automáticamente.

## Elegir el proyecto de inicio

Desde la raíz de VisualVim, si tienes BuscaTuGunpla en la carpeta vecina:

```bash
./target/release/visualvim ../BuscaTuGunpla
```

Pulsa **F2** o haz clic en el proyecto de la barra superior. Usa las flechas o `j` y `k` para
moverte. Pulsa Enter o haz clic en una fila para elegir una solución, una
aplicación o un perfil. La fila Configuración alterna entre Debug y Release.
Esc o F2 cierra el selector. Los cambios se guardan al elegirlos.

La búsqueda sube desde la ruta inicial hasta la primera carpeta con soluciones
o la raíz del repositorio. Si hay varias soluciones se abre el selector.
Pasar un archivo `.sln` o `.slnx` elige esa solución directamente. Pasar un
`.csproj` lo trata como proyecto independiente. Abrir otro buffer no cambia
el espacio de trabajo. Para abrir otra carpeta inicia otra sesión.

Con el SDK se consulta `dotnet sln … list` en segundo plano. Si falla, se intenta
leer la solución localmente. La clasificación inicial utiliza el XML del proyecto.
En una fila de proyecto .NET, pulsa `e` y confirma con `s` solo si confías en el
proyecto. Esto consulta OutputType e IsTestProject mediante MSBuild para la
configuración activa. La evaluación puede cargar código del repositorio. El
resultado de la consulta se conserva durante la sesión para esa configuración.

Se selecciona la primera aplicación disponible y se prefiere `https` si existe.
Solo se ofrecen perfiles con `commandName` igual a `Project`. Para BuscaTuHobby
se espera WebAPI con `https` y `http`. WebUI se muestra como frontend.
La selección se guarda por solución en `%LOCALAPPDATA%\visualvim\selections`
en Windows y en `${XDG_STATE_HOME:-~/.local/state}/visualvim/selections/`
en Linux. Incluye la ruta del proyecto, el nombre del perfil y la configuración.
No se guardan las variables
del perfil. Si desaparece el proyecto o el perfil, se elige uno disponible.

Abrir el selector no inicia servicios ni ejecuta una compilación. Al abrir
código C# se mantiene la integración de Roslyn descrita arriba.

## Compilar y ejecutar en Windows y Linux

Pulsa **F6** o haz clic en **Tareas**. Elige con las flechas y Enter, haz clic
en una opción o pulsa la letra correspondiente.

| Teclas | Acción |
|---|---|
| F6 y b | Compilar la solución o el proyecto independiente |
| F6 y r | Compilar y ejecutar la aplicación elegida en F2 sin depurar |
| F6 y w | Compilar y ejecutar con Hot Reload mediante `dotnet watch` |
| F6 y i | Detener y repetir la última tarea con su configuración original |
| F6 y x | Detener la tarea actual |
| F6 y o | Mostrar u ocultar el panel sin detener la tarea |
| F6 y m | Abrir la lista de problemas |
| F4 | Enfocar la salida o el inspector. Repetir para ocultarlo |
| F8 o F6 y e | Saltar al siguiente problema con ubicación de MSBuild |

También se admiten Ctrl+Shift+B, Ctrl+F5 y Shift+F5 para compilar, ejecutar
y detener si la terminal distingue esas combinaciones. F5 inicia o continúa la depuración. Con el foco en la salida, usa las flechas para recorrer
el historial, Enter para abrir un error, Fin para seguir los logs y Esc para
volver al editor. Puedes hacer clic en una línea de error.

Si hay cambios pendientes, pulsa `s` para guardar todos los archivos y continuar
o Esc para cancelar. Si hay un archivo sin nombre o falla la escritura, resuelve
el error en Neovim antes de reintentar. La compilación puede restaurar paquetes
y ejecutar tareas de MSBuild. Usa estas acciones en proyectos de confianza.

**BuscaTuGunpla** ejecuta migraciones y carga datos al iniciar en Development.
Antes de ejecutar o usar Hot Reload, verifica el destino aislado de SQL Server
según su guía operativa. La aplicación gestiona Angular mediante SpaProxy.
VisualVim no lanza otro servidor frontend.

Cada sesión admite una tarea activa. Rust conserva las últimas 2.000 entradas
de salida y divide líneas largas en bloques de 8 KiB. Al detener, envía SIGINT
al grupo propio y espera hasta tres segundos antes de forzar el cierre. Los
procesos que crean su propia sesión pueden quedar fuera de ese grupo. La salida
no es una terminal interactiva y la entrada estándar del proceso está cerrada.

## UI-17 · Salida de compilación y terminal

Al iniciar o restaurar una sesión, ambas vistas están ocultas.
**Ver → Salida** y **Ver → Terminal** comparten una sola franja de ancho
completo. Mostrar una vista oculta la otra. Compilar, ejecutar o depurar
abre Salida automáticamente. Los errores pueden activar Problemas y una
pausa del depurador muestra el inspector.

[Inicio](ui-33/despues/inicio.png) · [Salida](ui-33/despues/164x38.png) · [Terminal](ui-33/despues/terminal.png)

Salida muestra los comandos de .NET y su registro. En la
vista Salida, con espacio suficiente, el pie muestra los errores y avisos
únicos detectados y el número de líneas conservadas. Pulsa **F4** para
enfocar el panel, **Tab** para alternar con Problemas y **F8** para saltar
al siguiente diagnóstico.

Abre **Ver → Terminal** o pulsa **Alt+J**.
La sesión arranca en la carpeta de trabajo de VisualVim al primer uso.
En Windows se intenta iniciar `pwsh` y después `powershell.exe`, sin cargar
perfiles. En Linux se usa la ruta absoluta de `$SHELL` o `/bin/sh`.
Una instancia independiente de Neovim sin configuración de usuario gestiona
la pseudoterminal, sus colores y el tamaño de la cuadrícula.

| Acción en la terminal | Control |
|---|---|
| Volver al editor conservando la sesión | Esc |
| Ocultar la terminal cuando tiene el foco | Alt+J |
| Enfocar la salida o el inspector | F4 |
| Interrumpir el comando en primer plano | Ctrl+C |
| Cerrar el intérprete | Escribir `exit` y pulsar Enter |
| Iniciar otra sesión tras salir | Alt+J |

Las teclas de función siguen asignadas al IDE. Cambiar de panel, ocultarlo o
redimensionar la ventana conserva el directorio y las variables de la sesión.
Los comandos que escribas en la terminal se ejecutan independientemente de
las tareas de F6. Al cerrar VisualVim también se cierra la sesión integrada.

## UI-18 · Barra de estado

La última fila muestra la rama Git y añade `*` si hay cambios locales.
Para abrir Lazygit, pulsa Alt+G o haz clic en la rama de la barra inferior.
F2 abre el selector de proyecto.

VisualVim lee `TargetFramework` o `TargetFrameworks` al cargar el proyecto.
Por ejemplo, `net10.0` aparece como **.NET 10.0**. Si el destino depende de
condiciones, variables o archivos importados, puede omitirse. La versión del
SDK instalado se consulta por separado.

A la derecha se muestran la línea, la columna visual, la sangría, la
codificación y el fin de línea del búfer activo. El indicador **>** identifica
el panel que recibe las teclas. Al reducir el ancho se ocultan detalles
para conservar el foco, el modo y los avisos de depuración.

## UI-19 · Proporciones y redimensionamiento

La distribución toma como referencia [UI.jpeg](../UI.jpeg). Para ver la interfaz
con una densidad similar, prueba una terminal de **164 × 38**
columnas y filas con el tema Visual Studio TUI.

| Tamaño de la terminal | Distribución predeterminada |
|---|---|
| Desde 120 columnas y 24 filas | Marcos redondeados y una columna de separación entre paneles vecinos |
| De 100 a 119 columnas y al menos 24 filas | Marcos sin espacio intermedio |
| Desde 100 columnas y menos de 24 filas | Paneles sin marcos para aprovechar la altura |
| Menos de 100 columnas | Explorador flotante con F1 y panel inferior compartido entre salida y terminal |

El explorador ocupa cerca del 23 % del ancho. Al abrirse, la franja inferior
reserva aproximadamente un cuarto de la altura y ocupa todo el ancho. En una pausa de depuración se da prioridad al inspector.
La barra inferior concentra el modo y la posición del cursor. La línea de
comandos de Neovim sigue disponible para mensajes y órdenes.

`node tests/ui/check_ui.mjs` comprueba los cambios de tamaño en la misma sesión con
un documento modificado, el retorno del explorador y el clic en el buscador.
Usa ConPTY en Windows y una pseudoterminal en Linux. Repite la secuencia
con RGB y con `NO_COLOR=1`. La fuente, el tamaño en píxeles y la barra de
título dependen del emulador de terminal.

## UI-20 · Iconos y resaltado de C#

El explorador alinea los nombres de carpetas y archivos del mismo nivel.
Las flechas de expansión usan un tono secundario. Las cabeceras indican
el panel con **▤** (explorador), **◇** (referencias), **≡** (salida),
**!** (problemas) y **›** (terminal). Al recibir el foco aparece **>**.
Estos símbolos son Unicode y no requieren instalar una Nerd Font.

En Visual Studio TUI los comentarios se muestran en cursiva, los métodos
en amarillo, los tipos en turquesa y el control de flujo en violeta.
Sin Roslyn, la extensión de sintaxis reconoce llamadas como
`AddSingleton<OrderService>()` y patrones `is null` e `is not null`.
Esta detección local se limita a una línea y a argumentos genéricos
cortos. Roslyn puede aportar información semántica adicional.

Para aproximar la tipografía de la referencia, selecciona una fuente
monoespaciada con negrita y cursiva en el perfil de la terminal. Por
ejemplo, prueba Cascadia Mono en Windows o DejaVu Sans Mono en Linux.
El emulador determina la familia, el tamaño y el soporte de cursiva.

## UI-21 · Menús y buscador

Los menús ajustan el ancho al contenido y alinean los atajos a la derecha.
En ventanas estrechas se conserva el nombre de la acción antes que el
atajo. Usa **Alt+M** para abrir el menú, **← / →** para cambiar de grupo,
**Inicio / Fin** para recorrer los extremos y **Enter** para elegir.
En la lista compacta de grupos, **→** abre el grupo seleccionado.

El buscador permite alternar entre nombres de archivo y contenido sin
volver a escribir la consulta. Desde 46 columnas aparecen las dos pestañas
junto al campo. El indicador **>** identifica la pestaña activa incluso
con `NO_COLOR=1`.

| Control | Acción |
|---|---|
| F3 o Ctrl+P | Buscar por archivo |
| F7 | Buscar texto en los archivos |
| Ctrl+U | Vaciar la consulta |
| ↑ / ↓ o rueda | Recorrer los resultados |
| Inicio / Fin | Seleccionar el primer o último resultado |
| RePág / AvPág | Retroceder o avanzar una página |
| Enter o clic | Abrir el resultado |
| Esc o × | Cerrar y volver al documento |

Desde 88 columnas, si hay altura suficiente, la vista previa muestra
el archivo al lado de los resultados. Al buscar texto se destaca la
primera coincidencia de la línea seleccionada y se recorta el inicio
si hace falta para verla. La vista previa lee hasta 512 KiB y muestra
hasta 512 caracteres por línea. Si la lista cambia entre pulsar y soltar
el ratón, se cancela el clic para evitar abrir otro archivo.

## UI-22 · Paneles redimensionables

En una terminal con ratón y marcos visibles (desde 100 columnas y 24 filas),
sitúa el puntero sobre un borde compartido. El borde se ilumina y muestra
**↔** o **↕**. Mantén pulsado el botón izquierdo, arrastra y suelta para
guardar. **Esc** cancela el cambio. Si la ventana pierde el foco o cambia
de tamaño durante el arrastre, se recuperan las proporciones anteriores.

| Borde | Ajuste | Valor inicial |
|---|---|---|
| Explorador y editor | Ancho del explorador | 23 % |
| Editor y paneles inferiores | Altura de la franja inferior | 25 % |

Para dejar espacio al código, el explorador reserva al menos 76 columnas
para el editor y conserva 24 para sí mismo. A 100 columnas exactas este
separador queda fijo. Los menús y diálogos tienen prioridad sobre los
separadores. La vista compacta conserva las preferencias guardadas.

Usa **Ver → Restablecer distribución** para volver a los dos valores
iniciales. El ajuste se comparte entre proyectos del mismo usuario.
VisualVim guarda las proporciones en `layout.json` junto a la preferencia
del tema, en `%LOCALAPPDATA%\visualvim` en Windows y
`$XDG_STATE_HOME/visualvim` (por defecto `~/.local/state/visualvim`)
en Linux. Si no se puede guardar, el cambio se aplica durante la sesión
y se muestra un aviso.

## UI-23 · Acoplamiento, ocultación automática y editor maximizado

En **Ver**, elige el lado del explorador. Al pasar de Salida a Terminal
se conserva la altura que hayas elegido con el separador horizontal.

| Control | Acción |
|---|---|
| **◆** en el explorador o la franja inferior | Activar la ocultación automática del explorador o de toda la franja inferior |
| **◇** en el mismo sitio | Volver a fijar el panel |
| **F1** | Mostrar el explorador |
| **F4** o **Alt+J** | Mostrar Salida o la terminal |
| **Alt+Z** o **Ver → Maximizar editor** o **Restaurar editor** | Maximizar o restaurar el editor |
| **Ver → Restablecer distribución** | Recuperar los tamaños iniciales y ocultar la franja inferior |

También puedes fijar y ocultar desde **Ver**. Un panel en modo automático
se recoge al devolver el foco al editor. Con el editor maximizado, F1,
F4 y Alt+J permiten acceder temporalmente a los paneles. Durante la ejecución de una tarea,
Salida se mantiene visible hasta que la ocultes o cambies de vista. Ocultar la terminal conserva
el proceso y su directorio de trabajo.

Las posiciones y la ocultación automática se guardan en `layout.json`
junto a las proporciones de UI-22. La maximización solo dura la sesión.
Los archivos de preferencias anteriores mantienen sus tamaños.

## UI-24 · Pestañas y cierre múltiple

Arrastra el **nombre** de una pestaña sobre otra para moverla a esa
posición. El documento activo se conserva. Pulsa **Esc** durante el
arrastre o suelta fuera de los nombres para cancelar. Soltar sobre **×**
durante un arrastre tampoco cierra el archivo.

Abre **Documentos abiertos** con **Alt+O**, el indicador de desbordamiento
**+N** o el botón derecho sobre una pestaña. El clic derecho selecciona
el documento en la lista sin cambiar el editor.

| Control en Documentos abiertos | Acción |
|---|---|
| ↑ / ↓, j / k, Inicio / Fin | Elegir documento |
| ← / → | Mover dentro del grupo de pestañas fijadas o sin fijar |
| p | Fijar o soltar la pestaña seleccionada |
| x | Cerrar únicamente la seleccionada |
| o | Cerrar las demás pestañas guardadas sin fijar |
| a | Cerrar todas las pestañas guardadas sin fijar |
| Enter / Esc | Abrir la selección o volver al editor |

Las pestañas fijadas llevan **◆** y van primero. Si el espacio es limitado,
la barra mantiene visible el documento activo y da prioridad a los fijados.
El orden y la fijación se guardan por carpeta. Las operaciones de cierre múltiple
conservan los documentos con cambios sin guardar (**\***), conflictos en
disco (**!**) o fijados. Neovim vuelve a revisar cada búfer antes del cierre.

## UI-25 · Grupos de edición

El menú **Ventana** permite trabajar con varios documentos a la vez. Cada
división abre otra vista del archivo activo con su propio cursor. Las vistas
del mismo archivo comparten los cambios, incluso antes de guardar.

| Atajo | Acción |
|---|---|
| Alt+V | Dividir verticalmente y abrir una vista a la derecha |
| Alt+S | Dividir horizontalmente y abrir una vista debajo |
| Alt+W / Alt+B | Pasar al grupo siguiente o anterior |
| Alt+= | Igualar tamaños |
| Alt+Q | Cerrar el grupo activo y conservar los documentos abiertos |

Haz clic en una vista para activarla. La marca **>** identifica el grupo
activo. La barra de pestañas, la rueda sobre ella y Ctrl+RePág/AvPág recorren
los documentos de ese grupo. Para ver dos archivos distintos, divide el
editor, pulsa **Alt+O** y elige con Enter otro archivo. La flecha **↗** marca
los documentos que puedes incorporar desde otro grupo.

El cierre múltiple se limita al grupo activo y protege los documentos
compartidos con otras vistas. Al cerrar una división, los documentos que
solo pertenecían a ella pasan al grupo que recibe el foco.
Si falta espacio para dividir, amplía el editor. Durante una
comparación con el disco, vuelve al editor antes de cambiar las divisiones.

## UI-26 · Restaurar el espacio de trabajo

Cierra VisualVim con `:qa` después de guardar los cambios o usa `:wqa`
para guardar y salir. Al volver a abrir la misma carpeta raíz, VisualVim
recupera las pestañas, su orden y fijación, las divisiones, el grupo activo,
el cursor de cada vista y la visibilidad del explorador. El panel inferior
siempre empieza oculto.
Si indicas un archivo al iniciar, ese documento recibe el foco. Al cambiar
el tamaño de la terminal se redistribuye el espacio disponible.

Solo se reabren archivos existentes dentro de la raíz. Se lee la versión
actual del disco. La sesión **no guarda texto sin guardar** ni documentos
sin nombre. Usar `:qa!` descarta los cambios pendientes. El cierre forzado
del proceso puede impedir que se actualice la sesión. Las terminales, las
tareas y el depurador se inician de nuevo solo cuando los solicitas.

Los registros JSON están en `%LOCALAPPDATA%\visualvim\sessions` en
Windows y en `$XDG_STATE_HOME/visualvim/sessions` en Linux (por defecto
`~/.local/state/visualvim/sessions`). Define `VISUALVIM_NO_SESSION=1`
para abrir una sesión independiente sin leer ni reemplazar la anterior.
El tema, las proporciones y el acoplamiento mantienen sus preferencias
globales.

## UI-27 · Recuperación de documentos

Por defecto, VisualVim revisa aproximadamente cada segundo los documentos con
cambios pendientes, incluidos los que aún no tienen nombre. Cuando el texto
cambia, actualiza una copia local independiente de la sesión de UI-26.
Tras un cierre inesperado, abre la misma carpeta raíz para ver el diálogo
**Recuperación de documentos**. Las copias más recientes aparecen primero.

Si Neovim encuentra un archivo de intercambio, puede mostrar primero el aviso
`E325`. Avanza con Espacio si aparece `-- More --` y elige abrir el original
en modo de solo lectura. Así conservas el intercambio y puedes revisar la
copia del IDE antes de guardarla con otro nombre.

| Tecla | Acción |
|---|---|
| Enter o r | Abrir la copia en una pestaña nueva sin nombre |
| Esc | Dejar las copias pendientes para el próximo inicio |
| d | Solicitar el descarte de la copia actual |
| s durante la confirmación | Eliminar solo esa copia |
| Esc durante la confirmación | Cancelar el descarte |

Revisa la pestaña recuperada y usa `:saveas ruta-nueva` para conservarla.
El archivo original permanece intacto. Al guardar o descartar cambios se
retira la copia del documento. Salir con `:qa!` descarta deliberadamente los
cambios de las pestañas abiertas, incluidas las recuperadas. Los cambios
posteriores a la última copia pueden perderse en una interrupción.

Las copias contienen **texto sin cifrar** en el perfil del usuario, bajo
`%LOCALAPPDATA%\visualvim\recovery` en Windows o
`$XDG_STATE_HOME/visualvim/recovery` en Linux (por defecto
`~/.local/state/visualvim/recovery`). Define `VISUALVIM_NO_RECOVERY=1`
antes de iniciar para desactivar la creación y lectura de estas copias.
Las copias anteriores se conservan. Esta opción es independiente de
`VISUALVIM_NO_SESSION` y del mecanismo de intercambio de Neovim.

## UI-28 · Centro de configuración

Abre **Editar → Opciones** o pulsa **Alt+,** (Alt y coma). Escribe para
buscar en todas las categorías. Por ejemplo, `numeros de linea` encuentra
«Números de línea» aunque omitas las tildes. En una terminal estrecha, usa
Tab para navegar entre las categorías sin la columna lateral.

| Categoría | Preferencias |
|---|---|
| Editor | Números de línea, números relativos, ajuste visual de líneas, caracteres invisibles y barra de navegación C# |
| Apariencia | Tema de color y resaltado de la línea activa |
| Recuperación | Copias automáticas e intervalo de 1, 3, 5, 10 o 30 segundos |
| Espacio de trabajo | Restauración de la sesión por carpeta y visibilidad del explorador |

| Control | Acción |
|---|---|
| Tab / Mayús+Tab | Ir a la categoría siguiente o anterior y limpiar la búsqueda |
| ↑ / ↓ o rueda | Seleccionar una opción |
| ← / → o clic en la fila | Cambiar el valor |
| F5 | Preparar los valores predeterminados de todas las categorías |
| Enter | Aceptar, guardar y aplicar los cambios |
| Esc | Cancelar, incluso después de pulsar F5 |

Las opciones son globales. Se guardan en `settings.json` bajo
`%LOCALAPPDATA%\visualvim` en Windows y `$XDG_STATE_HOME/visualvim`
en Linux (por defecto `~/.local/state/visualvim`). El tema comparte el
archivo de preferencias del selector **Alt+T**. El tema predeterminado
sigue siendo **Visual Studio TUI**.

Desactivar la restauración deja intacta la sesión previa y evita guardarla
al salir. Desactivar las copias detiene las nuevas actualizaciones. Los
borradores pendientes de otras sesiones se conservan. Las variables
`VISUALVIM_NO_SESSION` y `VISUALVIM_NO_RECOVERY` tienen prioridad sobre
las preferencias guardadas.

## UI-29 · Navegación de código C#

Cuando hay símbolos disponibles, aparecen dos selectores debajo de las
pestañas. El izquierdo indica el tipo que contiene la línea del cursor.
El derecho muestra el método, constructor o propiedad actual. Al cambiar
de vista, la barra sigue al documento activo.

| Control | Acción |
|---|---|
| Alt+C o clic en el selector izquierdo | Elegir un tipo del archivo |
| Alt+N o clic en el selector derecho | Elegir un miembro del tipo actual |
| Escribir / Retroceso | Filtrar por nombre o borrar caracteres |
| Tab / Mayús+Tab | Alternar entre tipos y miembros |
| ↑ / ↓, Inicio / Fin o rueda | Recorrer la lista |
| Enter o clic en un resultado | Ir a la declaración |
| Esc | Cancelar el salto |

Fuera de un tipo, el selector de miembros incluye todo el documento.
También puedes abrir ambos selectores desde **Editar**. Si necesitas más
espacio, desactiva **Editar → Opciones → Editor → Barra de navegación C#**.
Los atajos siguen disponibles cuando se oculta la barra.

VisualVim consulta `textDocument/documentSymbol` si el servidor de C# lo
ofrece. Mientras espera o si Roslyn no está disponible, usa un análisis
local de hasta 10 000 líneas y 1 MiB. Este análisis reconoce declaraciones
habituales de clases, interfaces, estructuras, registros y enumeraciones.
Puede omitir firmas complejas o código incompleto. Si el documento cambia
durante la consulta, se descarta la respuesta desactualizada.

## UI-30 · Mapa de código

La columna derecha de la vista activa representa el archivo completo.
Haz clic o arrastra para mover el cursor y centrar la línea elegida.
En modo normal, usa `gg`, `50%` y `G` para ir al inicio, al centro y al final.
La columna se oculta en espacios reducidos. Puedes desactivarla en
**Editar → Opciones → Editor → Mapa de código** (Alt+,).

| Marca | Significado |
|---|---|
| █ | Tramo visible. Las marcas dentro de él usan vídeo inverso |
| E / W / ! | Error, aviso o ambos en la misma zona |
| ● | Punto de interrupción |
| ◆ / ◇ | Punto de interrupción con error o solo con aviso |

El mapa usa los diagnósticos de Neovim y los puntos del documento activo.
El asterisco de la pestaña indica cambios sin guardar. El mapa no atribuye
esos cambios a líneas concretas.

## UI-31 · Búsqueda unificada

Pulsa **Ctrl+P** o haz clic en el buscador superior para empezar por
**Archivos**. Usa **Tab** o **Mayús+Tab** para cambiar de modo. También
puedes pulsar el nombre de cada modo. La consulta se conserva al cambiar.
**Ctrl+U** la borra.

| Modo | Qué puedes buscar |
|---|---|
| Archivos (F3) | Nombre o ruta dentro de la carpeta abierta |
| Texto (F7) | Texto literal en los archivos de la carpeta |
| Símbolos | Tipos y miembros del documento C# activo, incluidos los de otras clases |
| Comandos | Acciones de los menús por nombre, grupo o atajo |

Usa **↑ / ↓** y **Enter**, o haz clic en un resultado. **Esc** cancela
y devuelve el foco al panel de origen. Archivos y Texto usan ripgrep y
conservan la vista previa. En Símbolos, la cabecera indica si la lista
procede del análisis local o de Roslyn. Puedes buscar `Order.Save` para
distinguir métodos del mismo nombre. **Alt+C** y **Alt+N** siguen abriendo
los selectores de tipos y miembros desde el editor.

Para abrir Opciones, pulsa **Ctrl+P**, **Mayús+Tab**, escribe `opciones`
y pulsa **Enter**. Los comandos sin atajo muestran **—**. Los que indican
**No disponible** permanecen inactivos hasta que el contexto lo permita.

## UI-32 · Git y Lazygit opcional

Pulsa **Alt+G** para abrir Lazygit, que gestiona el control de versiones.
VisualVim conserva la barra de estado e identifica el foco con **> Lazygit**.

Para trabajar con el repositorio, elige **Git → Abrir Lazygit** o busca
`lazygit` en **Comandos** con **Ctrl+P** y **Mayús+Tab**. El menú indica
si falta Git, falta Lazygit en el `PATH` o la carpeta no tiene un repositorio
disponible. Puedes comprobar los ejecutables con `visualvim --doctor`.

Lazygit se abre en la carpeta de trabajo, en una terminal independiente
que se ajusta al tamaño de VisualVim. Recibe las teclas, incluido **Esc**.
Con sus atajos predeterminados, **?** muestra la ayuda y **q** permite salir.
Tus acciones en Lazygit se aplican al repositorio abierto.

Al terminar el proceso, VisualVim devuelve el foco al panel anterior,
actualiza la rama y el explorador y pide a Neovim que compruebe los cambios
en disco. La terminal de **Alt+J** conserva su directorio y sus procesos.

### Consultas de GitHub

El menú **Git** y el buscador de **Comandos** ofrecen issues y pull requests
abiertos o de cualquier estado. Requieren un remoto de GitHub, `gh` en el
PATH y una sesión de `gh auth login`. Funcionan sin Lazygit.

La lista muestra hasta 50 resultados por consulta. Pulsa **/** y escribe un
filtro de GitHub, por ejemplo `author:@me`. Enter ejecuta la búsqueda.
Recorre los resultados con ↑/↓ o la rueda. Un clic o Enter abre el detalle
con autor, enlace, descripción y las ramas del pull request. Esc vuelve a la
lista y otro Esc cierra el visor. **r** actualiza la consulta.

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

La prueba crea una solución temporal y la compila en los tres tamaños.
En la vista amplia también captura el inicio y la terminal al solicitarla.
Usa el completado local para mantener las mismas sugerencias en cada tamaño.
La prueba de Roslyn se ejecuta por separado. El renderizador reproduce la
salida de la PTY con libvterm y dibuja un cursor vertical en la posición
registrada. Los colores sin configurar, la forma del cursor y los glifos
pueden variar según el emulador. Las capturas iniciales documentan el
estado local de UI-32 antes de los cambios.

## Depurar .NET con F5

Elige un proyecto ejecutable y la configuración Debug con **F2**. Abre el
archivo C# del endpoint y haz clic en el margen de una línea ejecutable.
Pulsa **F5** o elige **Depurar → Depurar o continuar**. Envía una petición al endpoint. Al detenerse, la marca ▶ señala la
línea actual. El panel inferior muestra las variables del primer marco y la
pila de llamadas. Usa F4 y las flechas para desplazarte.

| Tecla | Menú | Acción |
|---|---|---|
| F5 | F6 y d | Iniciar o continuar |
| F9 | F6 y p | Alternar breakpoint |
| F10 | F6 y n | Avanzar una línea |
| F11 | F6 y l | Entrar en una llamada |
| Shift+F11 | F6 y u | Salir de una llamada |
| Shift+F5 | F6 y x | Detener o desconectar |
| | F6 y a | Adjuntar a un PID .NET autorizado del equipo local |
| | F6 y v | Alternar entre variables y salida durante una pausa |

Se necesita [NetCoreDbg](https://github.com/Samsung/netcoredbg). El IDE
busca primero la ruta indicada por `VISUALVIM_NETCOREDBG`, después
`netcoredbg` en el PATH y finalmente el binario que puede estar instalado
con la herramienta global EasyDotnet en Windows o Linux. Se elige la versión
más reciente que incluya el depurador para el sistema y la arquitectura
del ejecutable (x64 o ARM64). Si se define `VISUALVIM_NETCOREDBG` y la ruta
no es válida, corrígela o elimina la variable para usar la detección automática.

Rust compila el proyecto y consulta TargetPath, RunWorkingDirectory y RunArguments
en MSBuild. El perfil Project puede definir workingDirectory, commandLineArgs,
applicationUrl y environmentVariables. La sesión de depuración inicia el
ensamblado directamente mediante DAP. No abre el navegador ni inicia un segundo
`dotnet run`. Al adjuntar, el proceso existente mantiene su entorno y al
desconectar se solicita que siga en ejecución.

F9 crea una marca ○. Cambia a ● al recibir confirmación de NetCoreDbg y
vuelve a ○ al terminar la sesión. La marca identifica la línea solicitada.
El depurador puede resolverla en otra línea ejecutable. La vista muestra hasta 12 marcos y 50
variables del ámbito local, sin expansión de objetos. Se probó con un proyecto
de un único framework. La depuración de BuscaTuGunpla tiene la misma precaución
sobre SQL Server que la ejecución normal.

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

Para reproducir los controles con las herramientas locales, desde la raíz del repositorio:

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

## Alcance

Rust recibe los eventos `ext_linegrid` por MessagePack-RPC, aplica los cambios
y dibuja al recibir `flush`. Neovim controla los buffers y el autocompletado.
La interfaz reserva una fila inferior para la barra de estado. El editor embebido usa
`NVIM_APPNAME=visualvim` y funciona sin plugins personales.

Falta validar sesiones largas, pegados grandes y distintas terminales. La
integración directa de Angular sigue pendiente.
