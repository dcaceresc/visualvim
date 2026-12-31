# UI-34 · Verificación nativa de VisualVim

El 31 de diciembre de 2026 se ensayó VisualVim 0.1.0 en x64 durante INT-13. El código y las pruebas resultantes están en `c360eb8`, sobre `fd3f38d`. La referencia de rendimiento es UI-29 (`7f515b0`). Las dos compilaciones se hicieron en Release con Rust 1.101.0 y el archivo de bloqueo de cada revisión. Se usaron proyectos y preferencias temporales. Los resultados son locales.

| Entorno | Linux | Windows |
|---|---|---|
| Sistema | Arch Linux, kernel 7.3.11 | Windows 11, compilación 26300, VM KVM |
| Terminal de prueba | PTY, Neovim 0.12.6 | ConPTY, Neovim 0.13.0 |
| Node.js | 26.15.1 | 24.12.0 |
| SDK de .NET | 11.0.101 y 10.0.403 | 10.0.405 |
| ASP.NET Core de la API | 10.0.14 | 10.0.16 |
| NetCoreDbg | 3.1.2-1 | 3.2.0-1 |
| Git | 2.56.1 | 2.52.0.windows.1 |

Ambos entornos usaron `TERM=xterm-256color`, ripgrep 16.0.0, Lazygit 0.67.0 y Roslyn 5.13.0-1.26514.10. En Windows se usó Rust GNU con GCC 16.2.0. La primera compilación carecía de `dlltool` y el paquete LLVM por sí solo carecía de `libgcc`. Se añadió MinGW-w64 al PATH de la sesión de prueba.

## Resultado por sistema

Se ejecutaron los [controles de desarrollo](../desarrollo.md#verificación) por grupos. Se repitieron los casos afectados después de cada corrección. El registro incluye extractos de las ejecuciones locales aprobadas. La rama se mantuvo local y no se activó GitHub Actions.

| Comprobación | [Linux](linux.txt) | [Windows](windows.txt) |
|---|---:|---:|
| Formato, Clippy con advertencias como errores, Release y diagnóstico | Aprobado | Aprobado |
| Pruebas de Rust | 102/102 | 102/102 |
| Editor y espacio de trabajo | 11/11 | 11/11 |
| Interfaz | 2/2 | 2/2 |
| Integraciones y paquete portátil | 4/4 | 4/4 |
| API temporal de .NET | 1/1 | 1/1 |
| Casos específicos de Linux | 6/6 | No aplican |
| Total de integración | 24/24 | 18/18 |

- **Edición y recuperación.** Se probaron selección de solución, búsqueda local, navegación de símbolos, edición en grupos y guardado. Tras interrumpir el editor y cambiar el archivo en disco, se recuperó el borrador en otra pestaña sin sobrescribir el original.
- **Herramientas reales.** Se repitió la búsqueda con Roslyn y el recorrido de Git con Lazygit, además de los casos sin servidor y sin Lazygit. En Windows el diagnóstico ya resuelve el ejecutable señalado por el lanzador de .NET. Para issues y pull requests se usó una CLI simulada, sin acceder a cuentas reales.
- **Ejecución.** Se verificaron la cancelación de MSBuild, reinicio, errores, F9, F5, F10, conexión por PID, desconexión y Hot Reload. La API adjunta siguió respondiendo tras desconectar. Al cerrar el IDE se comprobó la terminación de los procesos propios.
- **Incidencias de Windows.** Una ruta temporal profunda produjo E303 en Neovim. Se repitieron los casos en el directorio temporal estándar. Para Guardar todo, Nuevo y Abrir se verificaron los menús porque ConPTY no transmitió los atajos CSI-u. La búsqueda espera la consulta completa antes del clic. Se corrigieron la retirada de archivos de control, la limpieza de directorios y la espera del indicador de PowerShell.

## Distribución y legibilidad

La [prueba de interfaz](../../tests/ui/check_ui.mjs) recorre cinco temas con RGB y con `NO_COLOR=1` en cada tamaño. Verifica el foco del teclado, la selección, los clics y la ausencia de secuencias RGB en modo monocromo. Al reducir y ampliar la terminal conserva el cambio sin guardar en `Program.cs`. Tras cada cambio mueve el cursor al final y hace clic en la D de `Demo`. La posición esperada es línea 1, columna 7. Para distinguir clics consecutivos se desactiva el doble clic solo en esa sesión.

| Captura de la PTY de Linux | Observación |
|---|---|
| [52 × 12](52x12.png) | Sin color. El menú compacto conserva la búsqueda y las sugerencias se distinguen por vídeo inverso. |
| [80 × 24](80x24.png) | El árbol flotante deja el ancho al editor. Se mantienen el destino y la codificación. |
| [100 × 30](100x30.png) | El árbol se acopla. La barra abrevia Checkout como Check… y conserva F2, Debug y Ctrl+P. |
| [140 × 40](140x40.png) | El árbol y el editor se separan por una columna. El registro ocupa todo el ancho. |
| [164 × 38](164x38.png) | Se ven las dos sugerencias, el modo de inserción y la rama junto a la versión de .NET. |

Las [cuadrículas de texto](cuadriculas.md) coincidieron en ambos sistemas. En una repetición a 100 × 30 la reconstrucción de ConPTY mostró una secuencia de color incompleta. La captura ahora rechaza esa salida. Se repitió la prueba en los cinco tamaños.

Las capturas se generan con [libvterm y SVG](../../tools/visual/capture.mjs). La tipografía final depende del emulador. La [guía de pruebas](../../tests/README.md#repetir-la-comparación-de-ui-34) explica cómo guardar las cuadrículas y repetir la comparación.

## Rendimiento

El [comparador](../../tests/support/benchmark.mjs) alterna UI-29 e INT-13 en una PTY de 90 × 25 con el mismo archivo de dos líneas, sin servidor de lenguaje. El inicio incluye el proceso anfitrión de Neovim y termina al aparecer la primera línea. Se usa el mismo controlador de pruebas con un intervalo de lectura de 1 ms. La latencia se mide hasta recibir en la PTY cada una de las 60 teclas escritas. Se suma la memoria residente de Rust y Neovim, que puede contar páginas compartidas dos veces. La CPU corresponde a dos segundos de reposo sobre un núcleo.

Se muestra la mediana de tres sesiones por versión, incluido el p95 calculado por sesión. Las cifras permiten comparar versiones dentro de cada sistema. No miden el refresco físico ni el rendimiento en soluciones grandes.

| Sistema | Revisión | Inicio (ms) | p95 (ms) | Memoria (KiB) | CPU |
|---|---|---:|---:|---:|---:|
| Linux | UI-29 | 42,77 | 2,13 | 16 948 | 0,00 % |
| Linux | INT-13 | 33,58 | 2,17 | 17 840 | 0,00 % |
| Windows | UI-29 | 480,65 | 18,94 | 27 768 | 0,00 % |
| Windows | INT-13 | 548,14 | 19,18 | 28 224 | 0,77 % |

En Linux el inicio bajó 9,19 ms y la memoria subió 892 KiB. En la VM de Windows el inicio subió 67,49 ms y la memoria aumentó 456 KiB. La diferencia de p95 fue de 0,04 ms en Linux y 0,24 ms en Windows. Los intervalos de inicio en Windows se solapan y la medición de CPU es sensible a la resolución del contador. Tres repeticiones no bastan para atribuir las variaciones a un componente. Ninguna impidió completar los recorridos.
