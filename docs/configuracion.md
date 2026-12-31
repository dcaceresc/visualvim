# Configuración y sesiones

**Español** · [English](en/configuracion.md)

[Manual del IDE](manual.md) · [Todas las guías](README.md)

[Opciones](#centro-de-configuración) · [Tema](#selector-de-tema) · [Paneles](#paneles-redimensionables) · [Sesiones](#restaurar-el-espacio-de-trabajo) · [Borradores](#recuperación-de-documentos)

## Idioma

VisualVim se inicia en español. En **Editar → Opciones → Apariencia**, selecciona **Idioma / Language**. También puedes pulsar **Alt+,** y escribir `language` o `idioma`. Usa ← o → para elegir **English** o **Español**. **Enter** aplica el cambio y lo guarda para todas las carpetas. **Esc** lo cancela. **F5** y luego **Enter** restablecen todas las opciones, incluido el español.

En `settings.json`, la clave `language` admite `"es"` y `"en"`. Si falta o es inválida, se usa español. Las herramientas externas conservan su propio idioma.

## Centro de configuración

Abre **Editar → Opciones** o pulsa **Alt+,** (Alt y coma). Escribe para
buscar en todas las categorías. Por ejemplo, `numeros de linea` encuentra
«Números de línea» aunque omitas las tildes. En una terminal estrecha, usa
Tab para navegar entre las categorías sin la columna lateral.

| Categoría | Preferencias |
|---|---|
| Editor | Números de línea, números relativos, ajuste visual de líneas, caracteres invisibles y barra de navegación C# |
| Apariencia | Idioma, tema de color y resaltado de la línea activa |
| Recuperación | Copias automáticas e intervalo de 1, 3, 5, 10 o 30 segundos |
| Espacio de trabajo | Restauración de la sesión por carpeta y visibilidad del explorador |

| Control | Acción |
|---|---|
| Tab / Mayús+Tab | Ir a la categoría siguiente o anterior y limpiar la búsqueda |
| ↑ / ↓ o rueda | Seleccionar una opción |
| ← / → o clic en la fila | Cambiar el valor |
| F5 | Preparar los valores predeterminados de todas las categorías |
| Enter | Aceptar, guardar y aplicar los cambios |
| Esc | Cancelar, incluso después de pulsar F5 |

Las opciones son globales. Se guardan en `settings.json` bajo
`%LOCALAPPDATA%\visualvim` en Windows y `$XDG_STATE_HOME/visualvim`
en Linux (por defecto `~/.local/state/visualvim`). El tema comparte el
archivo de preferencias del selector **Alt+T**. El tema predeterminado
sigue siendo **Visual Studio TUI**.

Desactivar la restauración deja intacta la sesión previa y evita guardarla
al salir. Desactivar las copias detiene las nuevas actualizaciones. Los
borradores pendientes de otras sesiones se conservan. Las variables
`VISUALVIM_NO_SESSION` y `VISUALVIM_NO_RECOVERY` tienen prioridad sobre
las preferencias guardadas.

## Selector de tema

Pulsa **Alt+T** desde el editor, el árbol o un panel, o elige **Elegir tema
de color** en Inicio. Cierra antes cualquier otro diálogo.

| Acción | Resultado |
| --- | --- |
| ↑ / ↓ o k / j | Previsualizar Visual Studio TUI, Claro, Alto contraste, VisualVim oscuro o Visual Studio oscuro |
| Enter o clic sobre una fila | Aplicar y guardar para todos los proyectos |
| Esc o Alt+T | Volver al tema que tenía la marca `•` al abrir el selector |

El cambio se aplica sin reiniciar. Neovim ajusta su opción `background`
antes de recibir los estilos compartidos. Con `NO_COLOR=1` puedes guardar
una preferencia para el siguiente inicio con color. Durante esa sesión
se conservan los colores predeterminados de la terminal.

La preferencia se guarda en `%LOCALAPPDATA%\visualvim\theme` en Windows
y en `$XDG_STATE_HOME/visualvim/theme` en Linux. Si no se define
`XDG_STATE_HOME`, se usa `~/.local/state/visualvim/theme`. Si el archivo
falta o el valor es desconocido, se usa Visual Studio TUI. Las preferencias
anteriores con valor `dark` mantienen VisualVim oscuro. Si falla la escritura, la
barra inferior avisa y el tema sigue activo durante la sesión.

**Visual Studio TUI** es el tema inicial del IDE. Usa un fondo
azul casi negro, resalta la línea del cursor y aplica un degradado al archivo
activo del árbol. Al enfocar el árbol, el degradado sigue la selección y el
punto identifica el archivo abierto. Desde 100 columnas y 24 filas se muestran
marcos redondeados con el foco en violeta. En terminales más pequeñas se
reserva ese espacio para el contenido. Con `NO_COLOR=1`, el foco se distingue
por el marcador `>` y la negrita. Alt+T permite recuperar el tema clásico.

## Tema compartido con Neovim

La selección visual y el elemento elegido del menú de completado usan el
mismo color que las filas seleccionadas. En una búsqueda con `:set hlsearch`,
la coincidencia actual aparece subrayada y las demás en un color distinto. El subrayado
permite distinguirlas también con `NO_COLOR=1`. La línea de pausa conserva
los colores de sintaxis de Neovim sobre un fondo cálido.

## Iconos y resaltado de C#

El explorador alinea los nombres de carpetas y archivos del mismo nivel.
Las flechas de expansión usan un tono secundario. Las cabeceras indican
el panel con **▤** (explorador), **◇** (referencias), **≡** (salida),
**!** (problemas) y **›** (terminal). Al recibir el foco aparece **>**.
Estos símbolos son Unicode y no requieren instalar una Nerd Font.

En Visual Studio TUI los comentarios se muestran en cursiva, los métodos
en amarillo, los tipos en turquesa y el control de flujo en violeta.
Sin Roslyn, la extensión de sintaxis reconoce llamadas como
`AddSingleton<OrderService>()` y patrones `is null` e `is not null`.
Esta detección local se limita a una línea y a argumentos genéricos
cortos. Roslyn puede aportar información semántica adicional.

Para aproximar la tipografía de la referencia, selecciona una fuente
monoespaciada con negrita y cursiva en el perfil de la terminal. Por
ejemplo, prueba Cascadia Mono en Windows o DejaVu Sans Mono en Linux.
El emulador determina la familia, el tamaño y el soporte de cursiva.

## Proporciones y redimensionamiento

La distribución toma como referencia [UI.jpeg](../UI.jpeg). Para ver la interfaz
con una densidad similar, prueba una terminal de **164 × 38**
columnas y filas con el tema Visual Studio TUI.

| Tamaño de la terminal | Distribución predeterminada |
|---|---|
| Desde 120 columnas y 24 filas | Marcos redondeados y una columna de separación entre paneles vecinos |
| De 100 a 119 columnas y al menos 24 filas | Marcos sin espacio intermedio |
| Desde 100 columnas y menos de 24 filas | Paneles sin marcos para aprovechar la altura |
| Menos de 100 columnas | Explorador flotante con F1 y panel inferior compartido entre salida y terminal |

El explorador ocupa cerca del 23 % del ancho. Al abrirse, la franja inferior
reserva aproximadamente un cuarto de la altura y ocupa todo el ancho. En una pausa de depuración se da prioridad al inspector.
La barra inferior concentra el modo y la posición del cursor. La línea de
comandos de Neovim sigue disponible para mensajes y órdenes.

## Paneles redimensionables

En una terminal con ratón y marcos visibles (desde 100 columnas y 24 filas),
sitúa el puntero sobre un borde compartido. El borde se ilumina y muestra
**↔** o **↕**. Mantén pulsado el botón izquierdo, arrastra y suelta para
guardar. **Esc** cancela el cambio. Si la ventana pierde el foco o cambia
de tamaño durante el arrastre, se recuperan las proporciones anteriores.

| Borde | Ajuste | Valor inicial |
|---|---|---|
| Explorador y editor | Ancho del explorador | 23 % |
| Editor y paneles inferiores | Altura de la franja inferior | 25 % |

Para dejar espacio al código, el explorador reserva al menos 76 columnas
para el editor y conserva 24 para sí mismo. A 100 columnas exactas este
separador queda fijo. Los menús y diálogos tienen prioridad sobre los
separadores. La vista compacta conserva las preferencias guardadas.

Usa **Ver → Restablecer distribución** para volver a los dos valores
iniciales. El ajuste se comparte entre proyectos del mismo usuario.
VisualVim guarda las proporciones en `layout.json` junto a la preferencia
del tema, en `%LOCALAPPDATA%\visualvim` en Windows y
`$XDG_STATE_HOME/visualvim` (por defecto `~/.local/state/visualvim`)
en Linux. Si no se puede guardar, el cambio se aplica durante la sesión
y se muestra un aviso.

## Acoplamiento, ocultación automática y editor maximizado

En **Ver**, elige el lado del explorador. Al pasar de Salida a Terminal
se conserva la altura que hayas elegido con el separador horizontal.

| Control | Acción |
|---|---|
| **◆** en el explorador o la franja inferior | Activar la ocultación automática del explorador o de toda la franja inferior |
| **◇** en el mismo sitio | Volver a fijar el panel |
| **F1** | Mostrar el explorador |
| **F4** o **Alt+J** | Mostrar Salida o la terminal |
| **Alt+Z** o **Ver → Maximizar editor** o **Restaurar editor** | Maximizar o restaurar el editor |
| **Ver → Restablecer distribución** | Recuperar los tamaños iniciales y ocultar la franja inferior |

También puedes fijar y ocultar desde **Ver**. Un panel en modo automático
se recoge al devolver el foco al editor. Con el editor maximizado, F1,
F4 y Alt+J permiten acceder temporalmente a los paneles. Durante la ejecución de una tarea,
Salida se mantiene visible hasta que la ocultes o cambies de vista. Ocultar la terminal conserva
el proceso y su directorio de trabajo.

Las posiciones y la ocultación automática se guardan en `layout.json`
junto a las proporciones de los paneles. La maximización solo dura la sesión.
Los archivos de preferencias anteriores mantienen sus tamaños.

## Foco, selección y pestañas

La pestaña o cabecera que recibe el teclado lleva `>` y subrayado. Al cambiar
de panel, `•` identifica la pestaña activa sin desplazar su título ni el cierre.
La barra inferior indica el destino del teclado en negrita.

La fila seleccionada lleva `>` y fondo celeste, o vídeo inverso con
`NO_COLOR=1`. En el árbol, `•` marca el archivo abierto y `·` recuerda la
última fila recorrida cuando vuelves al editor con Esc. Pulsa F1 para
retomar la navegación. Problemas, Salida, Variables y Pila usan la misma
distinción entre fila seleccionada y posición conservada.

En F6 las categorías tienen fondo neutro. Si el filtro no devuelve tareas,
«Sin coincidencias» aparece sin marca de selección. En áreas menores de
26 columnas o 5 filas útiles, Inicio muestra una pista compacta para escribir.

## Botones y enlaces de Inicio

Los botones de la barra superior y los enlaces de Inicio se
subrayan al pasar el puntero si la terminal informa del movimiento. Al
presionar el botón izquierdo se resalta toda la zona. La acción se ejecuta
al soltar dentro del mismo control. Arrastrar fuera cancela el clic aunque
el puntero vuelva a entrar. También se cancela al redimensionar, al recibir
un aviso de pérdida de foco o al cambiar la fase de ejecución.

Los atajos siguen disponibles sin ratón. Con `NO_COLOR=1` se mantienen el
subrayado y el vídeo inverso durante la pulsación.

## Restaurar el espacio de trabajo

Cierra VisualVim con `:qa` después de guardar los cambios o usa `:wqa`
para guardar y salir. Al volver a abrir la misma carpeta raíz, VisualVim
recupera las pestañas, su orden y fijación, las divisiones, el grupo activo,
el cursor de cada vista y la visibilidad del explorador. El panel inferior
siempre empieza oculto.
Si indicas un archivo al iniciar, ese documento recibe el foco. Al cambiar
el tamaño de la terminal se redistribuye el espacio disponible.

Solo se reabren archivos existentes dentro de la raíz. Se lee la versión
actual del disco. La sesión **no guarda texto sin guardar** ni documentos
sin nombre. Usar `:qa!` descarta los cambios pendientes. El cierre forzado
del proceso puede impedir que se actualice la sesión. Las terminales, las
tareas y el depurador se inician de nuevo solo cuando los solicitas.

Los registros JSON están en `%LOCALAPPDATA%\visualvim\sessions` en
Windows y en `$XDG_STATE_HOME/visualvim/sessions` en Linux (por defecto
`~/.local/state/visualvim/sessions`). Define `VISUALVIM_NO_SESSION=1`
para abrir una sesión independiente sin leer ni reemplazar la anterior.
El tema, las proporciones y el acoplamiento mantienen sus preferencias
globales.

## Recuperación de documentos

Por defecto, VisualVim revisa aproximadamente cada segundo los documentos con
cambios pendientes, incluidos los que aún no tienen nombre. Cuando el texto
cambia, actualiza una copia local independiente de la sesión guardada.
Tras un cierre inesperado, abre la misma carpeta raíz para ver el diálogo
**Recuperación de documentos**. Las copias más recientes aparecen primero.

Si Neovim encuentra un archivo de intercambio, puede mostrar primero el aviso
`E325`. Avanza con Espacio si aparece `-- More --` y elige abrir el original
en modo de solo lectura. Así conservas el intercambio y puedes revisar la
copia del IDE antes de guardarla con otro nombre.

| Tecla | Acción |
|---|---|
| Enter o r | Abrir la copia en una pestaña nueva sin nombre |
| Esc | Dejar las copias pendientes para el próximo inicio |
| d | Solicitar el descarte de la copia actual |
| s durante la confirmación | Eliminar solo esa copia |
| Esc durante la confirmación | Cancelar el descarte |

Revisa la pestaña recuperada y usa `:saveas ruta-nueva` para conservarla.
El archivo original permanece intacto. Al guardar o descartar cambios se
retira la copia del documento. Salir con `:qa!` descarta deliberadamente los
cambios de las pestañas abiertas, incluidas las recuperadas. Los cambios
posteriores a la última copia pueden perderse en una interrupción.

Las copias contienen **texto sin cifrar** en el perfil del usuario, bajo
`%LOCALAPPDATA%\visualvim\recovery` en Windows o
`$XDG_STATE_HOME/visualvim/recovery` en Linux (por defecto
`~/.local/state/visualvim/recovery`). Define `VISUALVIM_NO_RECOVERY=1`
antes de iniciar para desactivar la creación y lectura de estas copias.
Las copias anteriores se conservan. Esta opción es independiente de
`VISUALVIM_NO_SESSION` y del mecanismo de intercambio de Neovim.
