# Diagnóstico de VisualVim

**Español** · [English](en/diagnostico.md)

[Manual del IDE](manual.md) · [Todas las guías](README.md)

## Comprobar las herramientas

Ejecuta estos comandos desde la misma terminal que usas para abrir el IDE.

```sh
visualvim --version
visualvim --doctor
nvim --version
```

Si usas el binario recién compilado, sustituye `visualvim` por `./target/release/visualvim` en Linux o `.\target\release\visualvim.exe` en Windows.

El diagnóstico muestra las rutas, el origen de los recursos y el directorio de preferencias. No ejecuta las herramientas ni comprueba sus versiones. Para editar basta con Neovim 0.12 o posterior.

## Problemas frecuentes

| Síntoma | Qué comprobar |
|---|---|
| La terminal no encuentra VisualVim | Prueba la ruta completa del ejecutable y revisa el PATH según la [guía de instalación](../INSTALL.md). |
| El IDE informa de recursos incompatibles | Extrae el paquete completo en una carpeta nueva. Mantén el ejecutable y su carpeta `assets/nvim` de la misma versión. |
| Neovim muestra `E303` en Windows | Comprueba los permisos y la longitud de la ruta del archivo de intercambio. Si el proyecto está en una carpeta temporal muy profunda, prueba con una ruta más corta. |
| F3 o F7 no encuentra archivos o texto | Comprueba que el diagnóstico detecte `rg` y que la carpeta abierta sea la correcta. |
| El atajo no llega al IDE | Prueba **Alt+M** o **Ctrl+P** seguido de **Mayús+Tab** para elegir el comando por nombre. |
| Guardar como abre un diálogo gráfico | Define `VISUALVIM_TUI_FILES=1` antes de iniciar el IDE para usar el [gestor integrado](manual.md#menú-archivo). |
| La aplicación espera datos por teclado | La entrada de las tareas de F6 está cerrada. Abre **Ver → Terminal** y ejecuta `dotnet run --project ruta/al/proyecto.csproj` desde allí. |
| No puedo ejecutar el proyecto | Comprueba `dotnet --list-sdks`, elige una aplicación ejecutable con **F2** y abre **Ver → Problemas** para revisar la compilación. |
| F5 no inicia la depuración | Revisa la ruta de [NetCoreDbg](dotnet.md#depurar-net-con-f5). Si configuraste `VISUALVIM_NETCOREDBG`, su valor tiene prioridad. |
| Alt+G no abre Lazygit | Comprueba que la carpeta pertenezca a un repositorio y que el diagnóstico detecte Git y Lazygit. |
| No se cargan los issues o pull requests | Comprueba el remoto de GitHub y ejecuta `gh auth status`. Si falta la sesión usa `gh auth login` y vuelve a abrir la [consulta](manual.md#consultas-de-github). |
| Faltan pestañas o cambios pendientes | Comprueba la carpeta abierta, la ruta de preferencias y las opciones de [sesión](configuracion.md#restaurar-el-espacio-de-trabajo) y [recuperación](configuracion.md#recuperación-de-documentos). |

## C# solo muestra sugerencias locales

Abre un archivo de un proyecto restaurado y comprueba que el diagnóstico encuentre Roslyn.

VisualVim busca `nvim`, `rg` y `dotnet` en los directorios absolutos del PATH.
Para Roslyn también revisa `.dotnet/tools` dentro de `DOTNET_CLI_HOME` y de
la carpeta del usuario. En Windows busca el ejecutable `.exe`. Si el SDK de .NET
creó `roslyn-language-server.cmd`, VisualVim resuelve el ejecutable relativo
de la carpeta `.store` al que apunta el lanzador. Conserva ambos al mover la herramienta.
Si falta Roslyn, puedes instalarlo con un SDK de .NET 10 o posterior y volver
a abrir el editor.

```sh
dotnet tool install --global roslyn-language-server --prerelease
```
