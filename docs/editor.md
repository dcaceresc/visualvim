# Editor y explorador

**Español** · [English](en/editor.md)

[Manual del IDE](manual.md) · [Todas las guías](README.md)

[Explorar](#explorar-buscar-y-editar) · [Pestañas](#pestañas-y-cierre-múltiple) · [Grupos](#grupos-de-edición) · [Sugerencias](#editor-y-sugerencias) · [Navegación C#](#navegación-de-código-c) · [Mapa](#mapa-de-código)

## Explorar, buscar y editar

Al abrir una solución, el panel izquierdo muestra sus proyectos. Pulsa sobre una
carpeta para desplegarla y sobre un archivo para abrirlo. Haz clic en el título
del árbol para cambiar entre proyectos y carpetas. El botón × del árbol lo
oculta. A partir de 100 columnas el explorador se acopla a la izquierda y deja
al menos 76 columnas para el editor, incluidos sus bordes. Con menos espacio, F1 lo superpone y Esc
lo oculta. Al cambiar de documento se despliega su ruta en el árbol visible.

### Explorador de soluciones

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

## Lista de documentos

Los archivos de igual nombre muestran la parte de la ruta que los distingue,
como `Api/Program.cs` y `Worker/Program.cs`. La pestaña activa lleva `>`.
Cuando faltan columnas, **+N** indica cuántos documentos quedan ocultos.
Haz clic en el contador o pulsa **Alt+O** para ver todos los documentos.
Usa ↑, ↓ y Enter para elegir uno, o Esc para volver sin cambiar de archivo.
En la lista, `•` indica el documento activo, `*` los cambios sin guardar y
`!` un conflicto con el disco. Los avisos aparecen en la barra inferior.

## Pestañas y cierre múltiple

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

## Grupos de edición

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

## Editor y sugerencias

- Usa `i` para escribir, `Esc` para volver al modo normal y `v` para seleccionar.
- Abre otro archivo con `:edit ruta` y cambia de buffer con `:bnext`.
- Guarda con `:w` o `Ctrl+S` si la terminal lo permite. Sal con `:q` o guarda y sal con `:wq`.
- Para C# abre un archivo de un proyecto restaurado con el SDK de .NET y
  `roslyn-language-server` disponible en el PATH o en `~/.dotnet/tools`.
  Al escribir `System.Console.` deberían aparecer los miembros. Usa `Ctrl+Espacio`
  para pedir sugerencias, `Ctrl+N` para avanzar, `Ctrl+Y` para aceptar y
  `F12` en modo normal para ir a la definición.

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
| Siguiente o anterior con las sugerencias visibles | Ctrl+N o Ctrl+P |
| Aceptar | Ctrl+Y o Enter con una opción seleccionada |
| Descartar y conservar el texto escrito | Ctrl+E |

Con Roslyn conectado, las sugerencias proceden del servidor de C#. Sin
servidor, al escribir tres caracteres de un identificador se ofrecen
coincidencias de las 200 líneas anteriores y posteriores del mismo archivo.
Se marcan como `local`. La búsqueda local reconoce nombres ASCII y omite
líneas de más de 4096 bytes. Para resolver miembros de tipos y navegar a
definiciones se necesita Roslyn. En otros lenguajes el atajo manual usa el
completado de palabras de Neovim cuando no hay servidor.

## Navegación de código C#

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

## Mapa de código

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
