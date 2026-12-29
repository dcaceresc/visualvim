# VisualVim · Etapa 1D

Prototipo de terminal en Rust con Ratatui y una instancia de Neovim embebida
por proceso. El perfil habitual de `bin/visualvim` sigue disponible.

## Probar en Linux

Desde la raíz del repositorio, con Rust estable reciente y Neovim 0.12 o posterior en el PATH:

```bash
cargo build --release --locked --manifest-path prototype/Cargo.toml
./prototype/target/release/visualvim README.md
```

El argumento puede ser una carpeta, una solución, un proyecto o un archivo existente. Sin argumento se
usa el directorio actual. Para probar desde Herdr, ejecuta el binario en un
panel como cualquier aplicación de terminal. El binario lee `prototype/init.lua` y `prototype/navigation.lua`
desde la ruta de compilación. Vuelve a compilar si mueves el repositorio.

- Usa `i` para escribir, `Esc` para volver al modo normal y `v` para seleccionar.
- Abre otro archivo con `:edit ruta` y cambia de buffer con `:bnext`.
- Guarda con `:w` o `Ctrl+S` si la terminal lo permite. Sal con `:q` o guarda y sal con `:wq`.
- Para C# abre un archivo de un proyecto restaurado con el SDK de .NET y
  `roslyn-language-server` disponible en el PATH o en `~/.dotnet/tools`.
  Al escribir `System.Console.` deberían aparecer los miembros. Usa `Ctrl+Espacio`
  para pedir sugerencias, `Ctrl+N` para avanzar, `Ctrl+Y` para aceptar y
  `F12` en modo normal para ir a la definición.

## Explorar, buscar y editar

Al abrir una solución, el panel derecho muestra sus proyectos. Pulsa sobre una
carpeta para desplegarla y sobre un archivo para abrirlo. Haz clic en el título
del árbol para cambiar entre proyectos y carpetas. El botón × del árbol lo
oculta. Con menos de 72 columnas, F1 abre el árbol sobre el código.

| Acción | Control |
|---|---|
| Abrir o enfocar el árbol | F1 |
| Ocultar el árbol con el foco dentro | F1 |
| Navegar y abrir | ↑, ↓ y Enter |
| Subir al directorio padre o contraer | ← o Retroceso |
| Alternar solución y carpetas | Tab dentro del árbol |
| Volver al editor o cerrar una búsqueda | Esc |
| Buscar por nombre o ruta | F3 o Ctrl+P |
| Buscar texto literal | F7 |
| Cambiar de pestaña | Clic, rueda sobre la barra o Ctrl+RePág y Ctrl+AvPág |
| Cerrar un archivo guardado | × en la pestaña |
| Alternar un breakpoint | Clic a la izquierda del número de línea o F9 |

Para ambas búsquedas instala ripgrep (`rg`). Se consulta el contenido en disco
desde la raíz del espacio de trabajo. Usa ↑, ↓ y Enter o haz clic en un resultado.
Se muestran hasta 200 resultados por consulta. El árbol y la búsqueda omiten
carpetas generadas como `bin`, `obj`, `node_modules`, `dist` y `target`.

El asterisco indica cambios pendientes. La × conserva abierta una pestaña sin
guardar. En modo normal se comprueban los archivos abiertos cada segundo.
Si otro proceso modifica un archivo sin cambios locales, Neovim lo recarga.
Si también lo editaste, pulsa **! Ver** para comparar tu versión a la izquierda
con la de disco a la derecha. Pulsa `q` en la copia de disco para volver.
La comparación también se abre con `:CompararDisco`. Revisa el resultado antes
de guardar. La herramienta no fusiona las versiones automáticamente.

## Elegir el proyecto de inicio

Desde la raíz de VisualVim, si tienes BuscaTuGunpla en la carpeta vecina:

```bash
./prototype/target/release/visualvim ../BuscaTuGunpla
```

Pulsa **F2** o haz clic en el proyecto de la barra inferior. Usa las flechas o `j` y `k` para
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
La selección se guarda por solución en
`${XDG_STATE_HOME:-~/.local/state}/visualvim-poc/selections/`, con la ruta del
proyecto, el nombre del perfil y la configuración. No se guardan las variables
del perfil. Si desaparece el proyecto o el perfil, se elige uno disponible.

Abrir el selector no inicia servicios ni ejecuta una compilación. Al abrir
código C# se mantiene la integración de Roslyn descrita arriba.

## Compilar y ejecutar en Linux

Pulsa **F6** o haz clic en **Tareas**. Elige con las flechas y Enter, haz clic
en una opción o pulsa la letra correspondiente.

| Teclas | Acción |
|---|---|
| F6 y b | Compilar la solución o el proyecto independiente |
| F6 y r | Compilar y ejecutar la aplicación elegida en F2 sin depurar |
| F6 y w | Compilar y ejecutar con Hot Reload mediante `dotnet watch` |
| F6 y i | Detener y repetir la última tarea con su configuración original |
| F6 y x | Detener la tarea actual |
| F6 y o | Mostrar u ocultar la salida sin detener la tarea |
| F4 | Cambiar el foco entre la salida y el editor |
| F8 o F6 y e | Saltar al siguiente error con ubicación de MSBuild |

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

## Depurar .NET con F5

Elige un proyecto ejecutable y la configuración Debug con **F2**. Abre el
archivo C# del endpoint y haz clic en el margen de una línea ejecutable.
Pulsa **F5** o haz clic en **Depurar**. Envía una petición al endpoint. Al detenerse, la marca ▶ señala la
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

Se necesita [NetCoreDbg](https://github.com/Samsung/netcoredbg). El prototipo
busca primero la ruta indicada por `VISUALVIM_NETCOREDBG`, después
`netcoredbg` en el PATH y finalmente el binario que puede estar instalado
con la herramienta global EasyDotnet en Linux. No se carga el plugin de
Neovim ni se ejecuta el servidor de EasyDotnet. El binario se instala aparte.

Rust compila el proyecto y consulta TargetPath, RunWorkingDirectory y RunArguments
en MSBuild. El perfil Project puede definir workingDirectory, commandLineArgs,
applicationUrl y environmentVariables. La sesión de depuración inicia el
ensamblado directamente mediante DAP. No abre el navegador ni inicia un segundo
`dotnet run`. Al adjuntar, el proceso existente mantiene su entorno y al
desconectar se solicita que siga en ejecución.

La marca ● indica una solicitud de breakpoint. Puede quedar pendiente si falta
el PDB o la línea no es ejecutable. La vista muestra hasta 12 marcos y 50
variables del ámbito local, sin expansión de objetos. Se probó con un proyecto
de un único framework. La depuración de BuscaTuGunpla tiene la misma precaución
sobre SQL Server que la ejecución normal.

## Verificación

Desde `prototype/`:

```bash
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
python3 check.py
python3 check_selector.py
python3 check_navigation.py
python3 check_runner.py
python3 check_debug.py
python3 check_debug.py --attach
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
La interfaz reserva una fila inferior para el modo. No requiere plugins del
perfil principal. Usa `NVIM_APPNAME=visualvim-poc`.

Falta validar sesiones largas, pegados grandes y distintas terminales. La
integración directa de Angular sigue pendiente.
