# VisualVim · Manual del IDE

VisualVim usa Rust y Ratatui para la interfaz de terminal y Neovim embebido para la edición.

[Todas las guías](README.md) · [Instalación](../INSTALL.md) · [Solución de problemas](diagnostico.md)

## Primera sesión

Con Neovim 0.12 o posterior y VisualVim en el PATH, abre una terminal en tu carpeta de trabajo. Desde Herdr puedes usar cualquier panel de terminal.

```sh
visualvim --doctor
visualvim .
```

Si compilas desde el repositorio, usa `cargo run --release --locked -- .`. Puedes sustituir el punto por una ruta a un archivo, carpeta, solución o proyecto. Sin argumentos se abre la carpeta actual.

1. Pulsa **F1**, elige un archivo con las flechas y pulsa **Enter**. También puedes abrirlo con **Ctrl+O**.
2. Pulsa **i** para escribir. Comprueba que la barra inferior indique **INSERT**. Pulsa **Esc** para volver a **NORMAL**.
3. Guarda con **Ctrl+S** o escribe `:w` y pulsa **Enter** en modo normal. Para guardar una copia con otro nombre usa **Archivo → Guardar como…**.
4. Pulsa **Alt+H** para ver los atajos disponibles en el panel activo. Pulsa **Esc** para cerrar la ayuda.
5. Elige **Archivo → Salir** para cerrar el IDE.

## Guía por tareas

| Quiero… | Dónde empezar |
|---|---|
| Crear un proyecto o abrir otra carpeta | [Menú Archivo](#menú-archivo) |
| Encontrar un comando, archivo o símbolo | [Búsqueda unificada](#búsqueda-unificada) |
| Editar, comparar archivos o dividir la vista | [Editor y explorador](editor.md) |
| Ejecutar una aplicación y detenerme en una línea | [Primer proyecto .NET](dotnet.md) |
| Consultar el registro o abrir una consola | [Salida y terminal](#salida-de-compilación-y-terminal) |
| Revisar cambios, issues o pull requests | [Lazygit y GitHub](#git-y-lazygit) |
| Cambiar el tema o la distribución | [Configuración](configuracion.md) |
| Recuperar cambios sin guardar | [Recuperación de documentos](configuracion.md#recuperación-de-documentos) |
| Importar el estado anterior | [Migración desde el prototipo](#migración-desde-el-prototipo) |

## Inicio, ayuda y comandos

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

## Barra superior y búsqueda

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
- **Ventana** permite dividir la vista y cambiar de grupo.
- **Herramientas** abre las tareas .NET y el selector de tema. **Ayuda** muestra los atajos del panel activo.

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

Los menús ajustan el ancho al contenido y alinean los atajos a la derecha.
En ventanas estrechas se conserva el nombre de la acción antes que el
atajo. Usa **Alt+M** para abrir el menú, **← / →** para cambiar de grupo,
**Inicio / Fin** para recorrer los extremos y **Enter** para elegir.
En la lista compacta de grupos, **→** abre el grupo seleccionado.

## Búsqueda unificada

En modo normal, pulsa **Ctrl+P** o haz clic en el buscador superior para empezar por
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

## Contraste y foco

El extremo izquierdo de la barra inferior indica el modo de edición o el panel activo. Con F1 puedes
pasar al árbol y con Esc volver al editor. La cabecera activa lleva `>` y la
selección ocupa toda la fila. En el árbol, `•` identifica el archivo abierto.
El depurador usa `○` para puntos pendientes, `●` para confirmados y `▶` para la línea en pausa.

La paleta activa se comparte con Neovim. Para usar los colores
predeterminados de la terminal, define `NO_COLOR=1` al iniciar VisualVim.
La selección conserva el vídeo inverso y las marcas de foco siguen visibles.

La barra inferior distingue los modos con texto en negrita y un fondo
distinto para NORMAL, INSERT, VISUAL, REPLACE y COMMAND. Al cambiar de panel
indica dónde está el foco. A la derecha se agrupan la rama y la versión de .NET.
Si hay espacio, también aparece la solución, el resultado o la causa de la pausa. F6 muestra las acciones disponibles aunque la terminal sea estrecha.

## Barra de estado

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

## Salida de compilación y terminal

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

## Git y Lazygit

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

Para consultar GitHub en modo de solo lectura, elige **Git → GitHub · Ver issues abiertos** o **Git → GitHub · Ver pull requests abiertos**.

El menú **Git** y el buscador de **Comandos** ofrecen issues y pull requests
abiertos o de cualquier estado. Requieren un remoto de GitHub, `gh` en el
PATH y una sesión de `gh auth login`. Funcionan sin Lazygit.

La lista muestra hasta 50 resultados por consulta. Pulsa **/** y escribe un
filtro de GitHub, por ejemplo `author:@me`. Enter ejecuta la búsqueda.
Recorre los resultados con ↑/↓ o la rueda. Un clic o Enter abre el detalle
con autor, enlace, descripción y las ramas del pull request. Esc vuelve a la
lista y otro Esc cierra el visor. **r** actualiza la consulta.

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
