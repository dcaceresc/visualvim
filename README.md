# VisualVim

IDE de terminal para Linux y Windows escrito en Rust con Ratatui. Usa Neovim embebido para editar código y un cliente DAP en Rust para depurar proyectos .NET.

[Manual del IDE](docs/manual.md) · [Pruebas](tests/README.md) · [Integración en la raíz](docs/integracion-rust.md) · [Plan de interfaz](PLAN-UI.md) · [Plan funcional](PLAN.md)

![VisualVim con una solución .NET abierta](docs/ui-33/despues/inicio.png)

## Inicio

Instala Rust estable y Neovim 0.12 o posterior. Asegúrate de que `cargo` y `nvim` estén en el PATH. Desde la raíz del repositorio, abre la carpeta actual con este comando en Linux o Windows.

```sh
cargo run --release --locked -- .
```

Sustituye el punto por la ruta a una carpeta, solución, proyecto o archivo. Para comprobar las herramientas disponibles, sustituye el punto por `--doctor`.

El ejecutable queda en `target/release/visualvim` en Linux y en `target\release\visualvim.exe` en Windows. Por ahora carga los recursos Lua desde el repositorio. Si mueves la carpeta, vuelve a compilar.

En el primer inicio, el IDE [importa las preferencias, sesiones y borradores del prototipo](docs/manual.md#migración-desde-el-prototipo). Conserva `visualvim-poc` y respeta los archivos existentes en `visualvim`.

## Uso

| Atajo | Acción |
|---|---|
| F1 | Mostrar el explorador |
| F2 | Elegir proyecto y perfil de ejecución |
| Ctrl+P | Buscar archivos, texto, símbolos y comandos |
| Ctrl+S | Guardar |
| F6 | Abrir las tareas de .NET |
| F9 | Alternar un punto de interrupción |
| F5 | Iniciar o continuar la depuración |
| F4 | Mostrar u ocultar la salida |
| Alt+J | Mostrar u ocultar la terminal |
| Alt+G | Abrir Lazygit |
| Alt+H | Consultar la ayuda del panel activo |

## Herramientas opcionales

- El SDK de .NET permite compilar y ejecutar proyectos. NetCoreDbg permite depurarlos y Roslyn proporciona navegación y autocompletado para C#.
- Instala `rg` para buscar texto en el proyecto.
- Git muestra la rama y los cambios locales. Haz clic en la rama para abrir Lazygit.
- Para consultar issues y pull requests desde el menú Git, instala GitHub CLI y ejecuta `gh auth login`.
