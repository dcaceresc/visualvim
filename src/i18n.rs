//! Localize IDE labels before layout and filtering. Never translate file contents or tool output.
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_language(language: &serde_json_lenient::Value) {
    ENGLISH.store(language == "en", Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

macro_rules! tr_format {
    ($es:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::english() {
            format!($en $(, $arg)*)
        } else {
            format!($es $(, $arg)*)
        }
    };
}

macro_rules! tr_println {
    ($es:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        println!("{}", tr_format!($es, $en $(, $arg)*))
    };
}

pub fn tr(label: &str) -> &str {
    if !english() {
        return label;
    }
    match label {
        "Guarda los cambios y detén las tareas antes de cambiar de proyecto" => {
            "Save changes and stop tasks before switching projects"
        }
        "Entrada de terminal cerrada" => "Terminal input closed",
        "Lazygit · Consultando Git…" => "Lazygit · Checking Git…",
        "No se pudo generar la copia de recuperación" => "Could not create recovery copy",
        "Error de archivo" => "File error",
        "Error al abrir el archivo" => "Error opening file",
        "No hay una tarea para reiniciar" => "No task to restart",
        "Ya hay una tarea activa. Detén o reinicia desde F6." => {
            "A task is already running. Stop or restart it with F6."
        }
        "No se pudo colocar la marca" => "Could not set breakpoint",
        "PID no válido" => "Invalid PID",
        "Números de línea" => "Line numbers",
        "Muestra el número de cada línea en el margen." => "Show the line number in the margin.",
        "Números relativos" => "Relative numbers",
        "Muestra la distancia a la línea del cursor." => "Show the distance from the cursor line.",
        "Ajustar líneas largas" => "Wrap long lines",
        "Ajusta el texto al ancho de la ventana." => "Wrap text to fit the window.",
        "Caracteres invisibles" => "Invisible characters",
        "Muestra tabulaciones y espacios finales." => "Show tabs and trailing spaces.",
        "Barra de navegación C#" => "C# navigation bar",
        "Muestra el tipo y el miembro del cursor." => "Show the type and member at the cursor.",
        "Mapa de código" => "Code map",
        "Muestra la posición, los diagnósticos y los puntos de interrupción." => {
            "Show position, diagnostics and breakpoints."
        }
        "Tema de color" => "Color theme",
        "El selector rápido Alt+T usa el mismo tema." => "Alt+T uses the same theme picker.",
        "Resaltar línea activa" => "Highlight current line",
        "Destaca la línea o su número según el tema." => {
            "Highlight the line or its number depending on the theme."
        }
        "Copias automáticas" => "Automatic backups",
        "Guarda copias locales sin cifrar." => "Store unencrypted local backups.",
        "Intervalo de copia" => "Backup interval",
        "Solo se copian los documentos modificados." => "Only modified documents are backed up.",
        "Restaurar sesión" => "Restore session",
        "Recupera pestañas, grupos y cursores." => "Restore tabs, groups and cursors.",
        "Recordar paneles" => "Remember panels",
        "Recuerda si el explorador estaba visible." => "Remember whether the explorer was visible.",
        "sin carpeta de preferencias" => "preferences directory unavailable",
        "Sin nombre" => "Untitled",
        "No se pudo consultar TargetPath en MSBuild" => "MSBuild could not resolve TargetPath",
        "Falta TargetPath" => "Missing TargetPath",
        "Ensamblado no encontrado para la configuración elegida" => {
            "Assembly not found for the selected configuration"
        }
        "Perfil de lanzamiento no válido" => "Invalid launch profile",
        "Longitud DAP inválida" => "Invalid DAP length",
        "UTF-8 inválido en DAP" => "Invalid UTF-8 in DAP",
        "Depurando" => "Debugging",
        "NetCoreDbg cerró la conexión" => "NetCoreDbg closed the connection",
        "Solicitud rechazada" => "Request rejected",
        "Pausa sin hilo DAP" => "Paused without a DAP thread",
        "paso" => "step",
        "excepción" => "exception",
        "inicio" => "entry",
        "En pausa" => "Paused",
        "Iniciando depurador" => "Starting debugger",
        "Aplicación" => "Application",
        "Biblioteca" => "Library",
        "Pruebas" => "Tests",
        "Desconocido" => "Unknown",
        "SDK o solución no disponible · lectura local" => {
            "SDK or solution unavailable · local data"
        }
        "SDK .NET no disponible · solo edición" => ".NET SDK unavailable · editing only",
        "Revisa Properties/launchSettings.json" => "Check Properties/launchSettings.json",
        "Proyecto ilegible" => "Cannot read project",
        "XML no válido" => "Invalid XML",
        "Compilando" => "Building",
        "Iniciando" => "Starting",
        "En ejecución" => "Running",
        "Deteniendo" => "Stopping",
        "Desconectado" => "Disconnected",
        "Detenido" => "Stopped",
        "Finalizado · 0" => "Finished · 0",
        "Consola" => "Console",
        "API web" => "Web API",
        "Solución vacía" => "Empty solution",
        "Nombre no válido" => "Invalid name",
        "Plantilla no válida" => "Invalid template",
        "Error al crear el proyecto" => "Could not create project",
        "Sin rama Git" => "No Git branch",
        "Lazygit · Falta Git en PATH" => "Lazygit · Git missing from PATH",
        "Lazygit · Sin repositorio Git disponible" => "Lazygit · No Git repository available",
        "Lazygit · Falta lazygit en PATH" => "Lazygit · lazygit missing from PATH",
        "Sin descripción" => "No description",
        "Falta GitHub CLI (gh) en PATH" => "GitHub CLI (gh) missing from PATH",
        "No se pudo ejecutar gh" => "Could not run gh",
        "Inicia sesión con gh auth login" => "Sign in with gh auth login",
        "Revisa el remoto de GitHub del proyecto" => "Check the project's GitHub remote",
        "Error de gh. Revisa la red, el remoto y gh auth status" => {
            "gh error. Check network, remote and gh auth status"
        }
        "Respuesta de gh inválida" => "Invalid gh response",
        "Ejecutable sin directorio" => "Executable has no parent directory",
        "--title=Guardar como" => "--title=Save As",
        "Selector no disponible" => "File picker unavailable",
        "Destino no válido" => "Invalid destination",
        "Elige una carpeta" => "Choose a folder",
        "Archivo no disponible" => "File unavailable",
        "Archivo binario" => "Binary file",
        "Fuera de los primeros 512 KiB" => "Beyond the first 512 KiB",
        "Error de ripgrep" => "ripgrep error",
        "Canal de eventos cerrado" => "Event channel closed",
        "Cierre de terminal" => "Terminal closed",
        "Uso: visualvim [--doctor | --version | carpeta, solución, proyecto o archivo]" => {
            "Usage: visualvim [--doctor or --version or folder, solution, project or file]"
        }
        "Archivo" => "File",
        "Nuevo" => "New",
        "Abrir" => "Open",
        "Cancelar" => "Cancel",
        "Guardar" => "Save",
        "Guardar como…" => "Save As…",
        "Guardar todo" => "Save All",
        "Ctrl+Mayús+S" => "Ctrl+Shift+S",
        "Salir" => "Exit",
        "Editar" => "Edit",
        "Buscar texto" => "Find text",
        "Buscar archivo" => "Find file",
        "Ir al tipo" => "Go to type",
        "Ir al miembro" => "Go to member",
        "Opciones…" => "Options…",
        "Ver" => "View",
        "Explorador" => "Explorer",
        "Salida" => "Output",
        "Problemas" => "Problems",
        "Mostrar u ocultar panel" => "Toggle panel",
        "Abrir Lazygit" => "Open Lazygit",
        "GitHub · Ver issues abiertos" => "GitHub · View open issues",
        "GitHub · Ver todos los issues" => "GitHub · View all issues",
        "GitHub · Ver pull requests abiertos" => "GitHub · View open pull requests",
        "GitHub · Ver todos los pull requests" => "GitHub · View all pull requests",
        "Compilar" => "Build",
        "Ctrl+Mayús+B" => "Ctrl+Shift+B",
        "Ejecutar" => "Run",
        "Problema siguiente" => "Next problem",
        "Depurar" => "Debug",
        "Depurar o continuar" => "Debug or continue",
        "Alternar breakpoint" => "Toggle breakpoint",
        "Avanzar" => "Step over",
        "Entrar" => "Step into",
        "Salir de llamada" => "Step out",
        "Mayús+F11" => "Shift+F11",
        "Adjuntar a PID" => "Attach to PID",
        "Detener o desconectar" => "Stop or disconnect",
        "Herramientas" => "Tools",
        "Tareas .NET" => ".NET tasks",
        "Ventana" => "Window",
        "Dividir verticalmente" => "Split vertically",
        "Dividir horizontalmente" => "Split horizontally",
        "Grupo siguiente" => "Next group",
        "Grupo anterior" => "Previous group",
        "Igualar tamaños" => "Equalize sizes",
        "Cerrar grupo" => "Close group",
        "Ayuda" => "Help",
        "Atajos del editor" => "Editor shortcuts",
        "Archivo · Nuevo" => "File · New",
        "Proyecto o solución" => "Project or solution",
        "Ctrl+Mayús+N" => "Ctrl+Shift+N",
        "Archivo · Abrir" => "File · Open",
        "Ctrl+Mayús+O" => "Ctrl+Shift+O",
        "Carpeta" => "Folder",
        "Ctrl+Mayús+Alt+O" => "Ctrl+Shift+Alt+O",
        " Menú " => " Menu ",
        " / Sin perfil / " => " / No profile / ",
        "Búsqueda unificada" => "Unified search",
        "Buscar" => "Search",
        "Menú" => "Menu",
        "Desconectando" => "Disconnecting",
        "Listo" => "Ready",
        "Adjunto" => "Attached",
        " Cancelar " => " Cancel ",
        " F5 Continuar " => " F5 Continue ",
        " Desconectar " => " Disconnect ",
        " ■ Detener " => " ■ Stop ",
        " Detener " => " Stop ",
        " F10 Avanzar " => " F10 Step over ",
        " F11 Entrar " => " F11 Step into ",
        " ⇧F11 Salir " => " ⇧F11 Step out ",
        " ↻ Reiniciar " => " ↻ Restart ",
        "Sin perfil" => "No profile",
        "Espacios" => "Spaces",
        " Tab cambiar · Enter marco " => " Tab switch · Enter frame ",
        " Tab cambiar " => " Tab switch ",
        "  Sin variables" => "  No variables",
        "  Sin marcos" => "  No frames",
        "errores" => "errors",
        "avisos" => "warnings",
        "línea" => "line",
        "líneas" => "lines",
        "  F6 Tareas · Ctrl+Mayús+B Compilar" => "  F6 Tasks · Ctrl+Shift+B Build",
        "Falló ·" => "Failed ·",
        "Error de proceso ·" => "Process error ·",
        "sin ubicación" => "no location",
        "Todos" => "All",
        "Errores" => "Errors",
        "Avisos" => "Warnings",
        "Salida de compilación" => "Build output",
        "   Tab cambiar  F8 siguiente" => "   Tab switch  F8 next",
        "   Tab  F8" => "   Tab  F8",
        " Sin coincidencias · f cambiar filtro" => " No matches · f change filter",
        "Fall" => "Fail",
        " Falló sin diagnósticos reconocidos · Tab ver salida" => {
            " Failed without recognized diagnostics · Tab for output"
        }
        " Sin diagnósticos reconocidos · Tab ver salida" => {
            " No recognized diagnostics · Tab for output"
        }
        "No se pudo iniciar el intérprete · Alt+J reintentar" => {
            "Could not start shell · Alt+J to retry"
        }
        "Error de terminal" => "Terminal error",
        "Terminal desconectada · Alt+J reiniciar" => "Terminal disconnected · Alt+J to restart",
        "Esc volver" => "Esc back",
        "Clic o Alt+J para iniciar" => "Click or press Alt+J to start",
        "Nuevo proyecto o solución" => "New project or solution",
        "Abrir proyecto o solución" => "Open project or solution",
        "Abrir carpeta" => "Open folder",
        "Abrir archivo" => "Open file",
        "Guardar como" => "Save As",
        "Guardar como · Elige el destino en el gestor de archivos" => {
            "Save As · Choose a destination in the file manager"
        }
        "Creando proyecto o solución…" => "Creating project or solution…",
        " Archivo " => " File ",
        "Escribe un nombre o selecciona una entrada" => "Type a name or select an entry",
        "Ese nombre ya existe. Elige otro o usa ↓ para explorar" => {
            "Name already exists. Choose another or press ↓ to browse"
        }
        "Revisa la ruta y el tipo de archivo" => "Check the path and file type",
        " Enter aquí · ↓ explorar · Esc cancelar " => " Enter here · ↓ browse · Esc cancel ",
        " ↑↓ explorar · Enter aceptar · Esc cancelar " => {
            " ↑↓ browse · Enter accept · Esc cancel "
        }
        " Nombre: " => " Name: ",
        " Carpeta: " => " Folder: ",
        " Archivo: " => " File: ",
        "Consultando GitHub…" => "Querying GitHub…",
        "Sin resultados" => "No results",
        "Abiertos" => "Open",
        " ↑↓ leer · Esc volver " => " ↑↓ read · Esc back ",
        " Enter buscar · Esc cancelar " => " Enter search · Esc cancel ",
        " Enter ver · / buscar · r recargar · Esc salir " => {
            " Enter view · / search · r reload · Esc exit "
        }
        " Buscar  " => " Search  ",
        "Elegir proyecto y perfil" => "Choose project and profile",
        "Compilar, ejecutar o usar Hot Reload" => "Build, run or use Hot Reload",
        "Elegir tema de color" => "Choose a color theme",
        "Ver atajos del editor" => "View editor shortcuts",
        "↑ ↓ / j k    Recorrer el árbol" => "↑ ↓ / j k    Navigate tree",
        "Enter        Abrir archivo o desplegar carpeta" => {
            "Enter        Open file or expand folder"
        }
        "←            Contraer o subir al directorio padre" => {
            "←            Collapse or go to parent folder"
        }
        "Tab          Alternar solución y archivos" => {
            "Tab          Switch between solution and files"
        }
        "d / n        Dependencias / paquetes NuGet del proyecto" => {
            "d / n        Project dependencies / NuGet packages"
        }
        "Esc          Volver al árbol o al editor" => "Esc          Return to tree or editor",
        "F1           Ocultar el explorador" => "F1           Hide explorer",
        "Alt+J / Esc  Ocultar la terminal / volver al editor" => {
            "Alt+J / Esc  Hide terminal / return to editor"
        }
        "Ctrl+C       Interrumpir el comando en curso" => "Ctrl+C       Interrupt current command",
        "F4           Enfocar la salida o el depurador" => "F4           Focus output or debugger",
        "exit         Cerrar la sesión" => "exit         Close session",
        "↑ ↓          Seleccionar proyecto, perfil o configuración" => {
            "↑ ↓          Select project, profile or configuration"
        }
        "Enter        Aplicar y guardar la opción seleccionada" => {
            "Enter        Apply and save selection"
        }
        "e            Evaluar un proyecto de confianza con MSBuild" => {
            "e            Evaluate a trusted project with MSBuild"
        }
        "F2 / Esc     Volver al editor" => "F2 / Esc     Return to editor",
        "Tab / Mayús+Tab  Archivos, texto, símbolos y comandos" => {
            "Tab / Shift+Tab  Files, text, symbols and commands"
        }
        "F3 / F7      Cambiar entre archivos y texto" => {
            "F3 / F7      Switch between files and text"
        }
        "Inicio / Fin Primer o último resultado" => "Home / End   First or last result",
        "RePág / AvPág  Recorrer por páginas" => "PgUp / PgDn  Scroll by page",
        "Ctrl+U       Borrar la consulta" => "Ctrl+U       Clear query",
        "↑ ↓          Elegir un resultado" => "↑ ↓          Select a result",
        "Enter        Abrir, saltar o ejecutar" => "Enter        Open, jump or run",
        "Esc          Volver sin cambiar el documento" => {
            "Esc          Return without changing the document"
        }
        "↑ ↓ / j k    Recorrer documentos abiertos" => "↑ ↓ / j k    Browse open documents",
        "Enter        Cambiar al documento seleccionado" => {
            "Enter        Switch to selected document"
        }
        "← →          Mover dentro del grupo" => "← →          Move within group",
        "p / x        Fijar o soltar / cerrar una pestaña" => {
            "p / x        Pin or unpin / close tab"
        }
        "o / a        Cerrar otras / todas las guardadas" => {
            "o / a        Close others / all saved tabs"
        }
        "El cierre múltiple conserva cambios, conflictos y fijadas." => {
            "Bulk close keeps modified, conflicting and pinned tabs."
        }
        "• Activo     * Sin guardar     ! Conflicto en disco" => {
            "• Active     * Unsaved     ! Disk conflict"
        }
        "↑ ↓          Recorrer acciones disponibles" => "↑ ↓          Browse available actions",
        "/            Buscar una tarea por nombre" => "/            Find task by name",
        "Enter        Ejecutar la tarea seleccionada" => "Enter        Run selected task",
        "b / r / w    Compilar / ejecutar / Hot Reload" => "b / r / w    Build / run / Hot Reload",
        "d / p / a    Depurar o continuar / breakpoint / adjuntar" => {
            "d / p / a    Debug or continue / breakpoint / attach"
        }
        "m / e        Problemas / problema siguiente" => "m / e        Problems / next problem",
        "x            Cancelar, detener o desconectar según la sesión" => {
            "x            Cancel, stop or disconnect"
        }
        "Tab          Cambiar de vista en el panel" => "Tab          Switch panel view",
        "f            Filtrar errores o avisos en Problemas" => {
            "f            Filter errors or warnings in Problems"
        }
        "↑ ↓          Recorrer filas" => "↑ ↓          Browse rows",
        "Enter / F8   Abrir ubicación / problema siguiente" => {
            "Enter / F8   Open location / next problem"
        }
        "Fin          Seguir el registro de salida" => "End          Follow output log",
        "F4 / Esc     Ocultar el panel / volver al editor" => {
            "F4 / Esc     Hide panel / return to editor"
        }
        "Tab          Variables, Pila y Salida" => "Tab          Variables, Stack and Output",
        "← →          Elegir lista de inspección" => "← →          Select inspection list",
        "↑ ↓          Recorrer la lista activa" => "↑ ↓          Browse active list",
        "Enter        Inspeccionar el marco con código local" => {
            "Enter        Inspect frame with local code"
        }
        "F5 / F10     Continuar / avanzar" => "F5 / F10     Continue / step over",
        "F11          Entrar en llamada · Mayús+F11 salir" => {
            "F11          Step into · Shift+F11 step out"
        }
        "Alt+M        Menús · ← → cambiar · ↓ ↑ elegir · Enter abrir" => {
            "Alt+M        Menus · ← → switch · ↓ ↑ select · Enter open"
        }
        "Ctrl+P       Buscar archivos" => "Ctrl+P       Find files",
        "F1           Enfocar u ocultar el explorador" => "F1           Focus or hide explorer",
        "F3 / F7      Abrir archivo / buscar texto" => "F3 / F7      Open file / find text",
        "Alt+O        Documentos abiertos · ↗ de otro grupo" => {
            "Alt+O        Open documents · ↗ from another group"
        }
        "Alt+C / N    Ir al tipo o miembro de C#" => "Alt+C / N    Go to C# type or member",
        "Alt+V / S    Dividir vertical u horizontalmente" => {
            "Alt+V / S    Split vertically or horizontally"
        }
        "Alt+W / B    Grupo siguiente o anterior" => "Alt+W / B    Next or previous group",
        "Alt+= / Q    Igualar tamaños o cerrar el grupo" => {
            "Alt+= / Q    Equalize sizes or close group"
        }
        "F2           Elegir proyecto, perfil y configuración" => {
            "F2           Select project, profile and configuration"
        }
        "F6           Tareas · b compilar · r ejecutar · w Hot Reload" => {
            "F6           Tasks · b build · r run · w Hot Reload"
        }
        "F5 / F9      Depurar o continuar / alternar breakpoint" => {
            "F5 / F9      Debug or continue / toggle breakpoint"
        }
        "F4 / F8      Mostrar salida / problema siguiente" => {
            "F4 / F8      Show output / next problem"
        }
        "Alt+J        Abrir la terminal integrada" => "Alt+J        Open integrated terminal",
        "Bordes       Arrastrar para ajustar · Esc cancelar" => {
            "Borders      Drag to resize · Esc cancel"
        }
        "Alt+Z        Maximizar o restaurar el editor" => "Alt+Z        Maximize or restore editor",
        "◆ / ◇        Ocultar al salir / fijar panel" => "◆ / ◇        Auto-hide / pin panel",
        "Ver          Acoplar paneles o restablecer distribución" => {
            "View         Dock panels or reset layout"
        }
        "Alt+G        Abrir Lazygit" => "Alt+G        Open Lazygit",
        "Git          Ver issues y pull requests de GitHub" => {
            "Git          View GitHub issues and pull requests"
        }
        "Alt+T        Elegir tema de color" => "Alt+T        Choose color theme",
        "Alt+,        Opciones del editor y del espacio de trabajo" => {
            "Alt+,        Editor and workspace options"
        }
        "i / Esc      Insertar texto / volver al modo normal" => {
            "i / Esc      Insert text / return to normal mode"
        }
        "Ctrl+Espacio o Alt+/   Sugerencias · Ctrl+N/P elegir" => {
            "Ctrl+Space or Alt+/   Suggestions · Ctrl+N/P select"
        }
        "Ctrl+Y/E     Aceptar o cancelar una sugerencia" => {
            "Ctrl+Y/E     Accept or cancel a suggestion"
        }
        "Ctrl+Mayús+N / O   Nuevo / abrir proyecto o solución" => {
            "Ctrl+Shift+N / O   New / open project or solution"
        }
        "Ctrl+Mayús+Alt+O   Abrir carpeta" => "Ctrl+Shift+Alt+O   Open folder",
        "Ctrl+O       Abrir archivo" => "Ctrl+O       Open file",
        "Ctrl+S       Guardar el archivo" => "Ctrl+S       Save file",
        "Ctrl+Mayús+S Guardar todo" => "Ctrl+Shift+S Save all",
        "Alt+F4       Salir" => "Alt+F4       Exit",
        ":q           Cerrar la ventana de Vim" => ":q           Close Vim window",
        "i Escribir  F3 Abrir" => "i Type  F3 Open",
        "i Escribir" => "i Type",
        "Proyecto y perfil" => "Project and profile",
        " i  Escribir en un documento nuevo" => " i  Type in a new document",
        " ↑↓ recorrer · Esc volver " => " ↑↓ navigate · Esc back ",
        " Recuperación de documentos " => " Document recovery ",
        " Error de recuperación. Se conserva la copia." => " Recovery error. Backup retained.",
        " Se abrirá una copia nueva. Guarda con :saveas" => {
            " Opening a new copy. Save with :saveas"
        }
        " ¿Eliminar esta copia?  s Sí   Esc Cancelar" => " Delete this copy?  s Yes   Esc Cancel",
        " Enter Recuperar   d Descartar   Esc Más tarde" => {
            " Enter Recover   d Discard   Esc Later"
        }
        " Comandos " => " Commands ",
        " F7 Texto " => " F7 Text ",
        " F3 Archivos " => " F3 Files ",
        "1 resultado" => "1 result",
        " Tab modo · Esc volver " => " Tab mode · Esc back ",
        " Enter abrir · Tab modo · Esc volver " => " Enter open · Tab mode · Esc back ",
        "Archivo vacío" => "Empty file",
        " Símbolos " => " Symbols ",
        "Espera a que termine la consulta de .NET" => "Wait for the .NET query to finish",
        "Elige un proyecto .NET en F2" => "Choose a .NET project with F2",
        "Tipo evaluado por MSBuild" => "Type evaluated by MSBuild",
        "MSBuild no pudo determinar el tipo" => "MSBuild could not determine the type",
        "  Volver al editor" => "  Back to editor",
        "No se pudo guardar la selección" => "Could not save selection",
        "Consultando .NET…" => "Querying .NET…",
        "Proyectos" => "Projects",
        " Consultando .NET… " => " Querying .NET… ",
        " Elegir solución " => " Choose solution ",
        " Proyecto de inicio " => " Startup project ",
        " Alt+H Ayuda " => " Alt+H Help ",
        "Sin proyectos .NET" => "No .NET projects",
        "Enter elegir proyecto · e evaluar · ↓ perfiles · Esc cerrar" => {
            "Enter choose project · e evaluate · ↓ profiles · Esc close"
        }
        "Enter activar perfil · ↑↓ navegar · Esc volver" => {
            "Enter activate profile · ↑↓ navigate · Esc back"
        }
        "Enter alternar Debug y Release · Esc volver" => {
            "Enter toggle Debug and Release · Esc back"
        }
        "Enter elegir · ↑↓ navegar · Esc volver" => "Enter choose · ↑↓ navigate · Esc back",
        "Apariencia" => "Appearance",
        "Recuperación" => "Recovery",
        "Espacio de trabajo" => "Workspace",
        "[x] Sí" => "[x] Yes",
        " Opciones " => " Options ",
        " Tab Categoría · ↑ ↓ Elegir · ← → Cambiar " => {
            " Tab Category · ↑ ↓ Select · ← → Change "
        }
        " Buscar opciones  " => " Search options  ",
        "Desactivado por VISUALVIM_NO_RECOVERY" => "Disabled by VISUALVIM_NO_RECOVERY",
        "Desactivado por VISUALVIM_NO_SESSION" => "Disabled by VISUALVIM_NO_SESSION",
        " Sin coincidencias" => " No matches",
        " F5 Restablecer " => " F5 Reset ",
        " Enter Aceptar " => " Enter OK ",
        " Esc Cancelar " => " Esc Cancel ",
        "b  Compilar" => "b  Build",
        "r  Ejecutar" => "r  Run",
        "w  Hot Reload" => "w  Hot Reload",
        "i  Reiniciar" => "i  Restart",
        "x  Detener" => "x  Stop",
        "o  Mostrar u ocultar panel" => "o  Toggle panel",
        "e  Problema siguiente    F8" => "e  Next problem         F8",
        "d  Depurar o continuar   F5" => "d  Debug or continue    F5",
        "n  Avanzar               F10" => "n  Step over            F10",
        "l  Entrar                F11" => "l  Step into            F11",
        "u  Salir de llamada      Shift+F11" => "u  Step out             Shift+F11",
        "a  Adjuntar a PID" => "a  Attach to PID",
        "v  Ver salida o variables" => "v  View output or variables",
        "m  Problemas" => "m  Problems",
        "d  Continuar             F5" => "d  Continue             F5",
        "d  Depurar               F5" => "d  Debug                F5",
        "x  Desconectar" => "x  Disconnect",
        "x  Cancelar" => "x  Cancel",
        "Compilación y ejecución" => "Build and run",
        "Depuración" => "Debugging",
        "Paneles y diagnóstico" => "Panels and diagnostics",
        "Sin coincidencias" => "No matches",
        " Buscar tarea · " => " Find task · ",
        " Tareas .NET " => " .NET tasks ",
        " Esc volver " => " Esc back ",
        " Enter ejecutar · Esc volver " => " Enter run · Esc back ",
        " / Buscar · Enter ejecutar · Esc volver " => " / Search · Enter run · Esc back ",
        " / Buscar · Enter · Esc " => " / Search · Enter · Esc ",
        "¿Guardar cambios antes de continuar?\ns guardar y continuar · Esc cancelar" => {
            "Save changes before continuing?\ns save and continue · Esc cancel"
        }
        "Las pestañas fijadas van primero" => "Pinned tabs come first",
        "No hay pestañas guardadas sin fijar para cerrar" => "No saved unpinned tabs to close",
        " ! Comparar" => " ! Compare",
        " ← → mover · Enter abrir · Esc cerrar " => " ← → move · Enter open · Esc close ",
        " p Soltar " => " p Unpin ",
        " p Fijar " => " p Pin ",
        " x Cerrar " => " x Close ",
        " o Otras " => " o Others ",
        " o Cerrar otras " => " o Close others ",
        " a Guardadas " => " a Saved ",
        " a Cerrar guardadas " => " a Close saved ",
        "Escribe el texto que buscas" => "Enter search text",
        "Buscando…" => "Searching…",
        "Sin símbolos en este documento" => "No symbols in this document",
        "Clase" => "Class",
        "Interfaz" => "Interface",
        "Estructura" => "Struct",
        "Registro" => "Record",
        "No hay símbolos disponibles en este documento" => "No symbols available in this document",
        "Tipos" => "Types",
        "Miembros" => "Members",
        " Tipos · Alt+C " => " Types · Alt+C ",
        " Miembros · Alt+N " => " Members · Alt+N ",
        " Tab Cambiar · Enter Ir · Esc Cerrar " => " Tab Switch · Enter Go · Esc Close ",
        " Buscar " => " Search ",
        "Solución · Tab" => "Solution · Tab",
        "Archivos · Tab" => "Files · Tab",
        "Dependencias" => "Dependencies",
        "Sin declaraciones" => "No declarations",
        "[Dependencias]" => "[Dependencies]",
        "Explorador a la izquierda" => "Explorer on the left",
        "Explorador a la derecha" => "Explorer on the right",
        "Fijar explorador" => "Pin explorer",
        "Ocultar explorador al salir" => "Auto-hide explorer",
        "Fijar panel inferior" => "Pin bottom panel",
        "Ocultar panel al salir" => "Auto-hide bottom panel",
        "Restaurar editor" => "Restore editor",
        "Maximizar editor" => "Maximize editor",
        "Restablecer distribución" => "Reset layout",
        "no se pudo iniciar el proceso" => "could not start process",
        "error de terminal" => "terminal error",
        "terminal desconectada" => "terminal disconnected",
        "Tema" => "Theme",
        "Opciones" => "Options",
        "Símbolos" => "Symbols",
        "Árbol" => "Tree",
        "Documentos" => "Documents",
        "Búsqueda" => "Search",
        "Proyecto" => "Project",
        "Tareas" => "Tasks",
        "Pila" => "Stack",
        "Claro" => "Light",
        "Alto contraste" => "High contrast",
        "VisualVim oscuro" => "VisualVim dark",
        "Visual Studio oscuro" => "Visual Studio dark",
        " ↑ ↓ Probar · Enter guardar · Esc cancelar " => {
            " ↑ ↓ Preview · Enter save · Esc cancel "
        }
        " Enter guardar · Esc " => " Enter save · Esc ",
        " Tema de color " => " Color theme ",
        " NO_COLOR activo · colores ocultos" => " NO_COLOR active · colors hidden",
        " • Tema anterior" => " • Previous theme",
        "Método" => "Method",
        "Propiedad" => "Property",
        "Función" => "Function",
        "Idioma / Language" => "Language / Idioma",
        "El idioma cambia al aceptar." => "The language changes when you select OK.",
        _ => label,
    }
}
