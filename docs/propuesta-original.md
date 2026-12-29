# VisualVim — Plan de Arquitectura y Desarrollo (Rust + Ratatui + Neovim)

**VisualVim** es un entorno de desarrollo en terminal (TUI) multiplataforma (Windows y Linux) que envuelve **Neovim**, **Lazygit** y tu **Shell nativo** dentro de una interfaz estilo Visual Studio construida en Rust con Ratatui.

---

## 1. Arquitectura General: "Visual Studio Shell + Neovim Core"

En lugar de reescribir un editor de texto desde cero, **VisualVim** utiliza un único motor de pseudoterminales (`PtySession` + `vt100`) para renderizar instancias reales dentro de los paneles de Ratatui, complementado con comunicación RPC (`nvim --embed` o socket) para sincronizar pestañas, cursor y archivos abiertos.

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ [VS] VISUALVIM   File  Edit  View  Git  Build  Debug  Tools  Help       │
├───────────────────┬─────────────────────────────────────────────────────┤
│ SOLUTION EXPLORER │ [Program.cs]  [OrderService.cs]                     │
│ ▼ VisualVim.sln   ├─────────────────────────────────────────────────────┤
│   ▼ src/          │                                                     │
│     Program.cs    │         Instancia real de Neovim (`nvim`)           │
│     Order.cs      │     (Con tu init.lua, Tree-sitter, LSP y Vim)       │
│                   │                                                     │
│ [Dependencies]    │                                                     │
├───────────────────┴───────────────────┬─────────────────────────────────┤
│ BUILD OUTPUT                          │ POWERSHELL / BASH (PTY)         │
│ Build: 1 succeeded, 0 failed          │ PS /workspace> dotnet run       │
├───────────────────────────────────────┴─────────────────────────────────┤
│ [NORMAL] |  main* | .NET 10.0                        Ln 43, Col 5 | VS │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Stack Tecnológico (`Cargo.toml`)

```toml
[package]
name = "visualvim"
version = "0.1.0"
edition = "2024"
description = "IDE en terminal estilo Visual Studio impulsado por Neovim, Lazygit y Rust"

[dependencies]
# Núcleo TUI y eventos
ratatui = "0.29"
crossterm = { version = "0.28", features = ["event-stream"] }

# Asincronía
tokio = { version = "1", features = ["full"] }
futures = "0.3"

# Árbol de archivos (Solution Explorer)
tui-tree-widget = "0.23"

# Motor PTY universal (para Neovim, PowerShell/Bash y Lazygit)
portable-pty = "0.8"
vt100 = "0.15"

# Comunicación opcional RPC con Neovim (MessagePack)
rmp-serde = "1.3"
rmpv = "1.3"

# Git estático para la barra de estado
git2 = { version = "0.20", features = ["vendored-openssl", "vendored-libgit2"] }
dirs = "6.0"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
```

---

## 3. Estructura del Proyecto

```text
visualvim/
├── Cargo.toml
├── PLAN.md
├── assets/
│   └── visualvim.lua        # Configuración mínima inyectada a nvim (sin statusline duplicada)
└── src/
    ├── main.rs              # Inicialización de terminal, bucle principal y tokio
    ├── app.rs               # Estado global, panel con foco y estado de modales
    ├── event.rs             # Enrutamiento de teclado/ratón hacia el PTY activo
    ├── config.rs            # Carga de config.toml (~/.config/visualvim o %APPDATA%\visualvim)
    ├── ui/
    │   ├── mod.rs           # Grilla principal de 5 paneles + renderizado de popups
    │   ├── top_bar.rs       # Barra de menú superior y buscador (Ctrl+P)
    │   ├── explorer.rs      # Solution Explorer y pestañas Dependencies/NuGet
    │   ├── editor_pane.rs   # Barra de pestañas de buffers + lienzo PTY de Neovim
    │   ├── bottom.rs        # Split de Build Output y Shell integrado
    │   ├── git_popup.rs     # Ventana flotante modal que ejecuta Lazygit
    │   └── status.rs        # Barra inferior estilo Visual Studio (Rama Git, errores, Ln/Col)
    └── core/
        ├── platform.rs      # Detección de nvim, pwsh/bash y lazygit en Windows/Linux
        ├── pty.rs           # Abstracción reutilizable: `PtyWidget` (portable-pty + vt100)
        ├── nvim_bridge.rs   # Sincronización con Neovim (abrir archivo al hacer clic en Explorer)
        └── git.rs           # Lectura rápida de rama actual y estado del repositorio
```

---

## 4. Cómo se integran Neovim, Lazygit y el Shell

### 4.1. Un solo motor `PtyWidget` (`src/core/pty.rs`)
Tanto el editor central (**Neovim**), la terminal inferior (**PowerShell/Bash**) y el modal de Git (**Lazygit**) funcionan sobre la misma estructura:
- **Entrada (`stdin`):** Cuando un panel tiene el foco, `VisualVim` traduce las teclas de `crossterm` a bytes ANSI y las envía al PTY correspondiente.
- **Salida (`stdout`):** Un hilo `tokio` lee el flujo del PTY y actualiza una instancia de `vt100::Parser`.
- **Dibujado:** Ratatui lee las celdas del `vt100::Screen` (caracteres, colores RGB, negritas, posición del cursor) y las pinta dentro del `Rect` asignado al panel.

### 4.2. Integración limpia con Neovim (`src/core/nvim_bridge.rs`)
- **Lanzamiento limpio:** Se inicia `nvim` pasando un socket dedicado (`--listen <pipe_o_socket>`) y ocultando su propia barra inferior (`set laststatus=0 cmdheight=0`) para que la barra morada de **VisualVim** sea la única barra de estado en pantalla.
- **Conexión con el Solution Explorer:** Al seleccionar un archivo en el *Solution Explorer* (panel izquierdo) y presionar `Enter` (o hacer clic), VisualVim envía el comando `:edit <ruta_archivo><CR>` por el socket RPC de Neovim sin reiniciar el editor.
- **Respeta tu configuración:** Neovim carga tu `init.lua` / LazyVim personal, conservando tus temas, LSP (`csharp-ls`, `rust-analyzer`), Tree-sitter y atajos.

### 4.3. Flujo Git con Lazygit (`Ctrl + G` o `Space -> g -> g`)
- Si el foco está en el *Solution Explorer* o la barra superior (o usando el atajo global `Ctrl + G`), VisualVim abre un popup centrado (`85% x 85%`) con `Clear` + borde estilizado y ejecuta `lazygit`.
- Todas las teclas van a Lazygit hasta presionar `q`, momento en el que se cierra el modal y se refrescan el árbol de archivos y la rama `[main*]` de la barra inferior.

---

## 5. Compatibilidad Multiplataforma (Windows y Linux)

| Aspecto | Windows | Linux |
| :--- | :--- | :--- |
| **Backend PTY** | ConPTY (nativo vía `portable-pty`) | POSIX `openpty` (nativo vía `portable-pty`) |
| **Socket RPC de Neovim** | Named Pipe (`\\.\pipe\visualvim-nvim-<pid>`) | Unix Domain Socket (`/tmp/visualvim-nvim-<pid>.sock`) |
| **Shell Inferior** | `pwsh.exe` -> `powershell.exe` -> `cmd.exe` | `$SHELL` (`zsh`/`fish`/`bash`) -> `/bin/sh` |
| **Navegación entre paneles** | `Alt + Flechas` o `Ctrl + W` / Clic de ratón | `Alt + Flechas` o `Ctrl + W` / Clic de ratón |
| **Configuración** | `%APPDATA%\visualvim\config.toml` | `~/.config/visualvim/config.toml` |

---

## 6. Hoja de Ruta por Fases

### Fase 1: Motor `PtyWidget` + Layout de 5 paneles (Días 1–2)
- Implementar `src/core/pty.rs` capaz de renderizar cualquier programa de consola dentro de un `Rect` de Ratatui.
- Dibujar los 5 paneles de **VisualVim** y incrustar `nvim` real en el panel central y `pwsh`/`bash` en el panel inferior derecho.
- Implementar cambio de foco con clic de ratón o atajo global (`Alt + h/j/k/l` o `Ctrl + G` para abrir Lazygit).

### Fase 2: Solution Explorer interactivo + Puente RPC con Neovim (Días 3–5)
- Conectar `tui-tree-widget` al directorio actual.
- Conectar el socket RPC de Neovim (`rmpv`) para que abrir un archivo en el árbol ejecute `:e <archivo>` en el Neovim embebido y actualice las pestañas superiores.

### Fase 3: Modal de Lazygit + Barra de Estado dinámica (Días 6–7)
- Implementar `src/ui/git_popup.rs` con `Ctrl + G` lanzando `lazygit`.
- Leer con `git2` la rama actual (`main*`) y consultar por RPC a Neovim la línea/columna actual (`Ln X, Col Y`) para pintarla en la barra inferior morada.

### Fase 4: Panel `Build Output` y comandos de compilación (Días 8–10)
- Ejecutar tareas de compilación (`dotnet build`, `cargo build`, etc.) al pulsar `F6` y transmitir los logs en tiempo real al panel inferior izquierdo con conteo de errores y advertencias.

### Fase 5: Buscador rápido (`Ctrl + P`) y Menú Superior (Días 11–12)
- Añadir paleta de comandos / buscador difuso de archivos y acciones del menú (`File`, `Build`, `Git`, `Tools`).
