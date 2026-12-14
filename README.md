# VisualVim

Perfil mínimo de Neovim con el tema TokyoNight, la pantalla de inicio de VisualVim y una barra de estado. El editor usa los comandos y atajos nativos de Neovim.

## Inicio

Se requiere Neovim 0.12 o posterior y Git para descargar los componentes visuales la primera vez.

En Linux:

~~~bash
./bin/visualvim
./bin/visualvim /ruta/al/proyecto
./bin/visualvim '/ruta/archivo con espacios.txt'
~~~

En Windows:

~~~powershell
.\bin\visualvim.cmd .
.\bin\visualvim.cmd 'C:\Proyectos\archivo con espacios.txt'
~~~

`visualvim` usa el perfil aislado `NVIM_APPNAME=visualvim`. Puedes usar `--` para pasar opciones adicionales a Neovim. Usa `:edit` para abrir archivos, `:terminal` para abrir una terminal y `:help` para consultar los comandos del editor.

## Explorador de archivos

`Espacio e` abre o cierra el árbol de archivos a la derecha, desde el directorio actual. En la pantalla de inicio también puedes pulsar `e`. Dentro del árbol, `Enter` abre un archivo o despliega una carpeta, `h` contrae la carpeta y `Retroceso` sube un nivel.

Pulsa `Espacio` en modo normal y espera un instante para ver los atajos disponibles. El menú usa el diseño Helix de WhichKey. Pulsa la letra de la acción o `Esc` para cerrar el menú.

## Pestañas

La barra superior muestra **VisualVim** a la izquierda y una pestaña por archivo abierto. Usa `[b` y `]b` para cambiar de pestaña, o haz clic en su nombre. La `×` cierra el archivo.

## Línea de comandos

Pulsa `:` para abrir la línea de comandos flotante en la parte superior. Las sugerencias aparecen debajo mientras escribes. Usa `Tab` o `Mayús Tab` para recorrerlas, `Ctrl y` para aceptar la sugerencia sin ejecutar el comando y `Enter` para ejecutar el texto actual. `Esc` cierra la línea de comandos.
