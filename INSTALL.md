# Instalar VisualVim

**Español** · [English](INSTALL.en.md)

Necesitas Neovim 0.12 o posterior con `nvim` disponible en el PATH. Elige el archivo para tu sistema y arquitectura. El paquete incluye el IDE, los recursos de Neovim y esta guía. Rust y Node.js solo intervienen al compilar y empaquetar desde el código fuente.

## Linux

Guarda el archivo y su suma SHA-256 en la misma carpeta. Ajusta el nombre del ejemplo a la versión descargada. Ejecuta estos comandos desde esa carpeta.

```sh
nombre=visualvim-0.1.0-linux-x64
sha256sum -c "$nombre.tar.gz.sha256" &&
mkdir -p "$HOME/.local/opt" "$HOME/.local/bin" &&
tar -xzf "$nombre.tar.gz" -C "$HOME/.local/opt" &&
ln -s "$HOME/.local/opt/$nombre/visualvim" "$HOME/.local/bin/visualvim"
"$HOME/.local/bin/visualvim" --doctor
```

El enlace requiere que el nombre esté libre. Si ya existe, comprueba a qué apunta antes de actualizar. Incluye `$HOME/.local/bin` en el PATH para usar `visualvim` desde cualquier carpeta. También puedes ejecutar directamente el binario descomprimido.

## Windows

Guarda el ZIP y su archivo de suma SHA-256 en la misma carpeta. Desde PowerShell, ajusta el nombre del ejemplo y ejecuta lo siguiente.

```powershell
$nombre = 'visualvim-0.1.0-windows-x64'
$esperado = (Get-Content "$nombre.zip.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash "$nombre.zip" -Algorithm SHA256).Hash -ne $esperado) { throw 'Suma incorrecta' }
$destino = Join-Path $env:LOCALAPPDATA 'Programs'
Expand-Archive -LiteralPath "$nombre.zip" -DestinationPath $destino
$carpeta = Join-Path $destino $nombre
& (Join-Path $carpeta 'visualvim.exe') --doctor
```

Añade la carpeta que muestra `$carpeta` al PATH del usuario y abre una terminal nueva. También puedes ejecutar `visualvim.exe` directamente.

## Uso y actualización

- Ejecuta `visualvim .` desde tu proyecto. También puedes indicar una solución o un archivo. Pulsa Alt+H para abrir la ayuda.
- Conserva `assets/nvim` junto al ejecutable. El diagnóstico `visualvim --doctor` indica qué recursos y herramientas encontró. Si el paquete está incompleto o mezcla versiones, vuelve a extraerlo en una carpeta vacía.
- Para actualizar, cierra el IDE, extrae la nueva versión en otra carpeta y cambia el enlace o el PATH. Conserva la anterior hasta probar la nueva. Para volver atrás, apunta a la carpeta anterior.
- Para desinstalar, retira el enlace o la entrada del PATH y borra solo la carpeta extraída. Las preferencias y sesiones permanecen en `$XDG_STATE_HOME/visualvim` (por defecto `~/.local/state/visualvim`) o `%LOCALAPPDATA%\visualvim`.

## Instalación con Cargo

Si tienes el repositorio y Rust estable, también puedes ejecutar `cargo install --locked --path .` desde la raíz. Cargo instala únicamente el binario. En esta modalidad VisualVim usa una copia integrada de los recursos y la extrae a un directorio temporal durante la sesión. Para quitar esta instalación usa `cargo uninstall visualvim`.
