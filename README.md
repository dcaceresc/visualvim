# VisualVim

Perfil de Neovim con el tema **Visual Studio oscuro** de forma predeterminada, una pantalla de inicio, un explorador de archivos e integración con Git.

El perfil usa la [paleta de Visual Studio](colors/visualstudio.json) y permite volver al tema con `:colorscheme visualstudio`. El [prototipo Rust](prototype/README.md) inicia con **Visual Studio TUI**, una variante inspirada en [UI.jpeg](UI.jpeg). Pulsa **Alt+T** para cambiar la preferencia guardada o elegir el tema clásico.

[Ver el tema en el prototipo](docs/visualstudio.png)

[Propuesta y decisiones de arquitectura](propuesta.md) · [Plan de interfaz](PLAN-UI.md) · [Plan funcional](PLAN.md)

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

## Depurar .NET

Abre tu proyecto y un archivo `.cs` o `.fs`. Marca un punto de interrupción con `Espacio db`, pulsa `F5` y elige el proyecto que inicia la aplicación. EasyDotnet arranca la aplicación con su depurador netcoredbg integrado.

| Atajo | Acción |
| --- | --- |
| `F5` | Iniciar o continuar la depuración |
| `Shift+F5` o `Espacio dx` | Detener la depuración |
| `F10` | Avanzar una línea |
| `F11` / `Shift+F11` | Entrar en una llamada / salir de ella |
| `Espacio dv` / `Espacio ds` | Inspeccionar variables locales / ver la pila de llamadas |
| `Espacio dr` | Abrir o cerrar la consola de depuración |
| `Espacio dp` | Depurar con un perfil de `launchSettings.json` |
| `Espacio da` | Adjuntar el depurador a un proceso .NET que ya está en ejecución |

## Ejecutar, compilar y probar

Pulsa `Espacio r` para ver los atajos de ejecución. Con los comandos de EasyDotnet puedes elegir el proyecto en un selector.

| Atajo | Comando | Acción |
| --- | --- | --- |
| `Espacio rr` | `:DotnetRun` | Ejecutar un proyecto .NET |
| `Espacio rb` | `:DotnetBuild` | Compilar una solución o un proyecto .NET |
| `Espacio rt` | `:DotnetTest` | Ejecutar las pruebas de una solución o un proyecto .NET |
| `Espacio ro` | | Abrir una terminal en la carpeta del proyecto para ejecutar otros comandos |

Los comandos usan los archivos guardados. Ejecuta `:Dotnet` para ver más acciones, como `:Dotnet run profile`, `:Dotnet build solution` o `:Dotnet test solution`. `:Dotnet terminal toggle` muestra u oculta el panel de salida de EasyDotnet.

## Navegación por código

Coloca el cursor sobre una función, tipo o variable en modo normal.

| Atajo | Acción |
| --- | --- |
| `gd` o `Espacio cd` | Saltar a la definición. Si hay varias, elegir en el selector |
| `grr` o `Espacio cr` | Ver los usos del símbolo en un selector con vista previa. Pulsa `Enter` para abrir un resultado |
| `Ctrl o` | Volver a la ubicación anterior después de un salto |

Para C#, VisualVim activa Roslyn automáticamente al abrir un archivo `.cs` dentro de una solución (`.sln` o `.slnx`) o un proyecto (`.csproj`). Si te falta el servidor, instálalo con el SDK de .NET 10 o posterior y vuelve a abrir VisualVim.

~~~bash
dotnet tool install --global roslyn-language-server --prerelease
~~~

Para otros lenguajes, los atajos funcionan con un servidor LSP que admita estas operaciones. Si tienes una configuración de servidor en `lsp/<nombre>.lua` dentro de la carpeta que indica `:echo stdpath('config')`, actívala con `:lsp enable <nombre>`. Puedes consultar el estado de los servidores con `:checkhealth vim.lsp`.

## Abrir un proyecto

Pulsa `Espacio fp` como en LazyVim, `Espacio p`, o haz clic en **Proyecto** en la barra de estado. Desde la pantalla de inicio también puedes pulsar `p`. El selector muestra proyectos recientes y detecta proyectos en `~/dev`, `~/projects` y `~/source`. Escribe parte del nombre o de la ruta para filtrar y pulsa `Enter` para abrir el proyecto.

Para abrir otra carpeta, pulsa `Ctrl o` dentro del selector. Usa `Tab` para completar la ruta. También puedes abrirla directamente con `:OpenProject ~/source/mi-proyecto`.

La carpeta pasa a ser el proyecto activo de la pestaña. El explorador se abre en esa carpeta y las búsquedas de archivos y texto se limitan a ella. Los archivos que ya tenías abiertos siguen disponibles.

## Explorador de archivos

`Espacio e` abre o cierra el árbol de archivos a la derecha, desde el proyecto activo o el directorio actual. En la pantalla de inicio también puedes pulsar `e`. Dentro del árbol, `Enter` abre un archivo o despliega una carpeta, `h` contrae la carpeta y `Retroceso` sube un nivel.

El explorador usa iconos por tipo de archivo y carpeta. Selecciona una [Nerd Font](https://www.nerdfonts.com/font-downloads) en el perfil de tu terminal para ver los iconos.

Pulsa `Espacio` en modo normal y espera un instante para ver los atajos disponibles. El menú usa el diseño Helix de WhichKey. Pulsa la letra de la acción o `Esc` para cerrar el menú.

## Búsqueda

Haz clic en **Archivos** o **Texto** en la barra de estado inferior. También puedes usar `Espacio ff` para filtrar por nombre de archivo y `Espacio fw` para buscar palabras o frases dentro de los archivos. El selector muestra una vista previa. Pulsa `Enter` para abrir el archivo o saltar a la coincidencia.

Las búsquedas usan la carpeta del proyecto activo. Si aún no has abierto un proyecto, abarcan el repositorio Git del archivo activo o el directorio actual si trabajas fuera de un repositorio. Para buscar texto, instala [ripgrep](https://github.com/BurntSushi/ripgrep#installation) y asegúrate de que `rg` esté en el `PATH`. La búsqueda de archivos también puede usar `fd`.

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
