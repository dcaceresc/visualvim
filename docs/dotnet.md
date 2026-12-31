# Ejecutar y depurar .NET

**Español** · [English](en/dotnet.md)

[Manual del IDE](manual.md) · [Todas las guías](README.md)

[Proyecto de inicio](#elegir-el-proyecto-de-inicio) · [Tareas](#compilar-y-ejecutar-en-windows-y-linux) · [Problemas](#problemas-y-salida) · [Depuración](#depurar-net-con-f5)

## Primer proyecto de consola

Necesitas el SDK de .NET para ejecutar este ejemplo. Para depurar también necesitas NetCoreDbg. Comprueba las rutas con `visualvim --doctor`.

1. Abre VisualVim en una carpeta de trabajo donde aún no exista `Saludo`.
2. Elige **Archivo → Nuevo → Proyecto o solución**, selecciona **Consola** con **Tab**, escribe `Saludo` y pulsa **Enter**. El IDE abre la nueva carpeta.
3. Pulsa **F2**, comprueba que el destino sea `Saludo` y la configuración **Debug**. Cierra con **Esc**.
4. Pulsa **F6** y luego **r**. La primera compilación restaura los paquetes. Busca `Hello, World!` en [Salida](manual.md#salida-de-compilación-y-terminal).
5. Abre `Program.cs` con **F1**, sitúa el cursor en `Console.WriteLine` y pulsa **F9**. Pulsa **F5**. Cuando veas **▶**, pulsa **F5** otra vez para terminar.

También puedes crear el ejemplo desde una terminal y continuar en el paso 3.

```sh
dotnet new console --name Saludo --no-restore
visualvim Saludo
```

## Elegir el proyecto de inicio

Pulsa **F2** o haz clic en el proyecto de la barra superior. Usa las flechas o `j` y `k` para
moverte. Pulsa Enter o haz clic en una fila para elegir una solución, una
aplicación o un perfil. La fila Configuración alterna entre Debug y Release.
Esc o F2 cierra el selector. Los cambios se guardan al elegirlos.

La búsqueda sube desde la ruta inicial hasta la primera carpeta con soluciones
o la raíz del repositorio. Si hay varias soluciones se abre el selector.
Pasar un archivo `.sln` o `.slnx` elige esa solución directamente. Pasar un
`.csproj` lo trata como proyecto independiente. Abrir otro buffer no cambia
el espacio de trabajo. Usa **Archivo → Abrir → Carpeta** para cambiar de espacio de trabajo.

Con el SDK se consulta `dotnet sln … list` en segundo plano. Si falla, se intenta
leer la solución localmente. La clasificación inicial utiliza el XML del proyecto.
En una fila de proyecto .NET, pulsa `e` y confirma con `s` solo si confías en el
proyecto. Esto consulta OutputType e IsTestProject mediante MSBuild para la
configuración activa. La evaluación puede cargar código del repositorio. El
resultado de la consulta se conserva durante la sesión para esa configuración.

Se selecciona la primera aplicación disponible y se prefiere `https` si existe.
Solo se ofrecen perfiles con `commandName` igual a `Project`.
La selección se guarda por solución en `%LOCALAPPDATA%\visualvim\selections`
en Windows y en `${XDG_STATE_HOME:-~/.local/state}/visualvim/selections/`
en Linux. Incluye la ruta del proyecto, el nombre del perfil y la configuración.
No se guardan las variables
del perfil. Si desaparece el proyecto o el perfil, se elige uno disponible.

Abrir el selector no inicia servicios ni ejecuta una compilación. Al abrir
código C# se mantiene la integración de Roslyn descrita en la [guía de edición](editor.md#editor-y-sugerencias).

## Compilar y ejecutar en Windows y Linux

Pulsa **F6** o haz clic en **Herramientas → Tareas .NET**. Elige con las flechas y Enter, haz clic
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

Antes de iniciar una API, comprueba el perfil, la conexión a la base de datos y las tareas de inicio. Algunas aplicaciones ejecutan migraciones o cargan datos automáticamente. Para las pruebas usa un entorno aislado.

Cada sesión admite una tarea activa. Rust conserva las últimas 2.000 entradas
de salida y divide líneas largas en bloques de 8 KiB. En Windows usa Job Objects para detener los procesos que inicia. En Linux envía SIGINT
al grupo propio y espera hasta tres segundos antes de forzar el cierre. Los
procesos que crean su propia sesión pueden quedar fuera de ese grupo. La salida
no es una terminal interactiva y la entrada estándar del proceso está cerrada.

## Acciones según la sesión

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

## Problemas y salida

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
de un único framework.

## Inspección durante una pausa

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
