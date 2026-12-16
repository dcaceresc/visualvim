# VisualVim

Perfil mínimo de Neovim con el tema TokyoNight, una pantalla de inicio, un explorador de archivos e integración con Git.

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

## EasyDotnet

Al abrir VisualVim, si falta [EasyDotnet](https://www.nuget.org/packages/EasyDotnet), el editor ofrece instalarlo para tu usuario con el SDK de .NET. Selecciona `Instalar` para confirmar. Puedes seguir editando mientras se instala y una notificación te avisará del resultado. Selecciona `Ahora no` para posponerlo hasta el próximo inicio. Si `dotnet` no está disponible, VisualVim muestra un aviso para instalar el SDK.

## Explorador de archivos

`Espacio e` abre o cierra el árbol de archivos a la derecha, desde el directorio actual. En la pantalla de inicio también puedes pulsar `e`. Dentro del árbol, `Enter` abre un archivo o despliega una carpeta, `h` contrae la carpeta y `Retroceso` sube un nivel.

Pulsa `Espacio` en modo normal y espera un instante para ver los atajos disponibles. El menú usa el diseño Helix de WhichKey. Pulsa la letra de la acción o `Esc` para cerrar el menú.

## Git y LazyGit

El explorador marca los archivos con cambios, el margen muestra los bloques modificados y la barra de estado indica la rama y el número de líneas añadidas, modificadas y eliminadas.

| Atajo | Acción |
| --- | --- |
| `Espacio gg` / `Espacio gG` | Abrir LazyGit en la raíz Git del archivo activo o en el directorio actual |
| `Espacio gs` / `Espacio gS` | Consultar el estado de Git o los stashes |
| `Espacio gd` / `Espacio gD` | Ver los bloques modificados o comparar con `origin` |
| `Espacio gl` / `Espacio gL` | Ver el historial desde la raíz Git o desde el directorio actual |
| `Espacio gf` / `Espacio gb` | Ver el historial del archivo o de la línea actual |
| `Espacio gB` / `Espacio gY` | Abrir o copiar el enlace al archivo en el remoto |
| `Espacio fg` | Buscar archivos de Git |
| `]h` / `[h` | Ir al bloque de cambios siguiente o anterior |
| `Espacio gh` | Ver acciones para preparar, restaurar, previsualizar o comparar cambios |
| `Espacio uG` | Alternar los marcadores de Git del margen |

Para activar `gg` y `gG`, instala [LazyGit](https://github.com/jesseduffield/lazygit#installation) y asegúrate de que `lazygit` esté en el `PATH` al iniciar VisualVim. Se abre dentro de Neovim con los colores del tema y permite editar archivos en la misma instancia.

## Pestañas

La barra superior muestra **VisualVim** a la izquierda y una pestaña por archivo abierto. Usa `[b` y `]b` para cambiar de pestaña, o haz clic en su nombre. La `×` cierra el archivo.

## Línea de comandos

Pulsa `:` para abrir la línea de comandos flotante en la parte superior. Las sugerencias aparecen debajo mientras escribes. Usa `Tab` o `Mayús Tab` para recorrerlas, `Ctrl y` para aceptar la sugerencia sin ejecutar el comando y `Enter` para ejecutar el texto actual. `Esc` cierra la línea de comandos.
