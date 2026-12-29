use crate::{
    Message,
    ui::{self, Focus},
    workspace::name,
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEvent, KeyEventKind, KeyModifiers as Mods, MouseEventKind as Mouse,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};
use std::{
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::SyncSender,
    thread,
};

const START: &[(Key, &str, &str)] = &[
    (Key::F(3), "F3", "Abrir archivo"),
    (Key::F(7), "F7", "Buscar texto"),
    (Key::F(2), "F2", "Elegir proyecto y perfil"),
    (Key::F(6), "F6", "Compilar, ejecutar o usar Hot Reload"),
    (Key::Char('g'), "Alt+G", "Consultar cambios de Git"),
    (Key::Char('t'), "Alt+T", "Elegir tema de color"),
    (Key::Char('h'), "Alt+H", "Ver atajos del editor"),
];

fn hints(focus: Focus) -> &'static [&'static str] {
    match focus {
        Focus::Tree => &[
            "↑ ↓ / j k    Recorrer el árbol",
            "Enter        Abrir archivo o desplegar carpeta",
            "←            Contraer o subir al directorio padre",
            "Tab          Alternar solución y archivos",
            "d / n        Dependencias / paquetes NuGet del proyecto",
            "Esc          Volver al árbol o al editor",
            "F1           Ocultar el explorador",
        ],
        Focus::Terminal => &[
            "Alt+J / Esc  Volver al editor sin cerrar la sesión",
            "Ctrl+C       Interrumpir el comando en curso",
            "F4           Enfocar la salida o el depurador",
            "exit         Cerrar la sesión",
        ],
        Focus::Projects => &[
            "↑ ↓          Seleccionar proyecto, perfil o configuración",
            "Enter        Aplicar y guardar la opción seleccionada",
            "e            Evaluar un proyecto de confianza con MSBuild",
            "F2 / Esc     Volver al editor",
        ],
        Focus::Search => &[
            "Escribe para buscar en la carpeta de trabajo.",
            "F3 / F7      Cambiar entre archivos y texto",
            "Inicio / Fin Primer o último resultado",
            "RePág / AvPág  Recorrer por páginas",
            "Ctrl+U       Borrar la consulta",
            "↑ ↓          Elegir un resultado y ver su contenido",
            "Enter        Abrir el archivo en la coincidencia",
            "Esc          Volver sin cambiar el documento",
        ],
        Focus::Documents => &[
            "↑ ↓ / j k    Recorrer documentos abiertos",
            "Enter        Cambiar al documento seleccionado",
            "← →          Mover dentro del grupo",
            "p / x        Fijar o soltar / cerrar una pestaña",
            "o / a        Cerrar otras / todas las guardadas",
            "El cierre múltiple conserva cambios, conflictos y fijadas.",
            "• Activo     * Sin guardar     ! Conflicto en disco",
        ],
        Focus::Tasks => &[
            "↑ ↓          Recorrer acciones disponibles",
            "/            Buscar una tarea por nombre",
            "Enter        Ejecutar la tarea seleccionada",
            "b / r / w    Compilar / ejecutar / Hot Reload",
            "d / p / a    Depurar o continuar / breakpoint / adjuntar",
            "m / e        Problemas / problema siguiente",
            "x            Cancelar, detener o desconectar según la sesión",
        ],
        Focus::Problems | Focus::Output => &[
            "Tab          Cambiar de vista en el panel",
            "f            Filtrar errores o avisos en Problemas",
            "↑ ↓          Recorrer filas",
            "Enter / F8   Abrir ubicación / problema siguiente",
            "Fin          Seguir el registro de salida",
            "F4 / Esc     Volver al editor",
        ],
        Focus::Variables | Focus::Stack => &[
            "Tab          Variables, Pila y Salida",
            "← →          Elegir lista de inspección",
            "↑ ↓          Recorrer la lista activa",
            "Enter        Inspeccionar el marco con código local",
            "F5 / F10     Continuar / avanzar",
            "F11          Entrar en llamada · Mayús+F11 salir",
        ],
        _ => &[
            "Alt+M        Menús · ← → cambiar · ↓ ↑ elegir · Enter abrir",
            "Ctrl+P       Buscar archivos",
            "F1           Enfocar u ocultar el explorador",
            "F3 / F7      Abrir archivo / buscar texto",
            "Alt+O        Documentos abiertos · ↗ de otro grupo",
            "Alt+C / N    Ir al tipo o miembro de C#",
            "Alt+V / S    Dividir vertical u horizontalmente",
            "Alt+W / B    Grupo siguiente o anterior",
            "Alt+= / Q    Igualar tamaños o cerrar el grupo",
            "F2           Elegir proyecto, perfil y configuración",
            "F6           Tareas · b compilar · r ejecutar · w Hot Reload",
            "F5 / F9      Depurar o continuar / alternar breakpoint",
            "F4 / F8      Enfocar panel / problema siguiente",
            "Alt+J        Abrir la terminal integrada",
            "Bordes       Arrastrar para ajustar · Esc cancelar",
            "Alt+Z        Maximizar o restaurar el editor",
            "◆ / ◇        Ocultar al salir / fijar panel",
            "Ver          Acoplar paneles o restablecer distribución",
            "Alt+G        Rama y cambios de Git",
            "Alt+T        Elegir tema de color",
            "Alt+,        Opciones del editor y del espacio de trabajo",
            "i / Esc      Insertar texto / volver al modo normal",
            "Ctrl+Espacio o Alt+/   Sugerencias · Ctrl+N/P elegir",
            "Ctrl+Y/E     Aceptar o cancelar una sugerencia",
            "Ctrl+S       Guardar el archivo",
            ":q           Cerrar la ventana de Vim",
        ],
    }
}

fn status(root: &Path) -> io::Result<Vec<String>> {
    let mut child = Command::new(crate::tools::resolve("git")?)
        .current_dir(root)
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.quotePath=false",
            "status",
            "--porcelain=v1",
            "--branch",
            "--untracked-files=normal",
            "--",
            ".",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut lines = Vec::new();
    let mut count = 0;
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if count < 201 {
            let clean: String = line.chars().filter(|c| !c.is_control()).collect();
            let label = if let Some(branch) = clean.strip_prefix("## ") {
                format!("Rama  {branch}")
            } else if let Some(file) = clean.strip_prefix("?? ") {
                format!("Nuevo    {file}")
            } else {
                clean
            };
            lines.push(label);
        }
        count += 1;
    }
    if !child.wait()?.success() {
        return Err(io::Error::other(
            "No se pudo consultar Git. Comprueba que la carpeta sea un repositorio.",
        ));
    }
    if count == 1 {
        lines.push("Sin cambios locales".into());
    }
    if count > 201 {
        lines.push(format!("… y {} entradas más", count - 201));
    }
    Ok(lines)
}

pub struct Guide {
    root: PathBuf,
    tx: SyncSender<Message>,
    pub welcome: bool,
    links: Vec<(Rect, Key)>,
    page: Option<Focus>,
    title: String,
    rows: Vec<String>,
    offset: usize,
    generation: u64,
    pub branch: Option<String>,
    pending: bool,
    refresh_again: bool,
}

impl Guide {
    pub fn new(root: PathBuf, welcome: bool, tx: SyncSender<Message>) -> Self {
        Self {
            root,
            welcome,
            tx,
            links: vec![],
            page: None,
            title: String::new(),
            rows: vec![],
            offset: 0,
            generation: 0,
            branch: None,
            pending: false,
            refresh_again: false,
        }
    }
    pub fn page(&self) -> Option<Focus> {
        self.page
    }
    pub fn help(&mut self, focus: Focus) {
        self.page = Some(Focus::Help);
        self.title = format!(" Ayuda · {} ", focus.label());
        self.rows = hints(focus).iter().map(|s| s.to_string()).collect();
        self.offset = 0;
    }
    fn git(&mut self) {
        self.page = Some(Focus::Git);
        self.title = " Git · Rama y cambios locales ".into();
        self.rows = vec!["Consultando Git…".into()];
        self.offset = 0;
        self.refresh_git();
    }
    pub fn refresh_git(&mut self) {
        if self.pending {
            self.refresh_again = true;
            return;
        }
        self.pending = true;
        self.generation += 1;
        let id = self.generation;
        let tx = self.tx.clone();
        let root = self.root.clone();
        thread::spawn(move || {
            let lines = status(&root).unwrap_or_else(|e| vec![e.to_string()]);
            let _ = tx.send(Message::Git(id, lines));
        });
    }
    pub fn result(&mut self, id: u64, rows: Vec<String>) {
        if id != self.generation {
            return;
        }
        self.pending = false;
        self.branch = rows
            .first()
            .and_then(|line| line.strip_prefix("Rama  "))
            .map(|branch| {
                let name = branch.strip_prefix("No commits yet on ").unwrap_or(branch);
                let name = name.split("...").next().unwrap_or(name);
                let dirty = rows
                    .get(1)
                    .is_some_and(|line| line != "Sin cambios locales");
                format!("{name}{}", if dirty { "*" } else { "" })
            });
        if std::mem::take(&mut self.refresh_again) {
            self.refresh_git();
        }
        if self.page == Some(Focus::Git) {
            self.rows = rows;
        }
    }
    pub fn controls(&self) -> impl Iterator<Item = (Rect, crate::bars::Hit)> + '_ {
        self.links
            .iter()
            .map(|&(rect, key)| (rect, crate::bars::Hit::Home(key)))
    }
    pub fn shortcut(key: Key) -> Event {
        let modifiers = if matches!(key, Key::Char('g' | 'h' | 't' | 'o')) {
            Mods::ALT
        } else {
            Mods::NONE
        };
        Event::Key(KeyEvent::new(key, modifiers))
    }
    pub fn handle(&mut self, event: &Event, focus: Focus) -> bool {
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => Some((k.code, k.modifiers)),
            _ => None,
        };
        let help = key == Some((Key::Char('h'), Mods::ALT));
        let git = key == Some((Key::Char('g'), Mods::ALT));
        if let Some(page) = self.page {
            match (key, event) {
                (Some((Key::Esc, _)), _)
                | (
                    _,
                    Event::Mouse(crossterm::event::MouseEvent {
                        kind: Mouse::Down(_),
                        ..
                    }),
                ) => self.page = None,
                _ if help || git => self.page = None,
                (Some((Key::Char('r'), _)), _) if page == Focus::Git => self.git(),
                (Some((Key::Up | Key::Char('k'), _)), _) => {
                    self.offset = self.offset.saturating_sub(1)
                }
                (Some((Key::Down | Key::Char('j'), _)), _) => self.offset += 1,
                (_, Event::Mouse(m)) if m.kind == Mouse::ScrollDown => self.offset += 3,
                (_, Event::Mouse(m)) if m.kind == Mouse::ScrollUp => {
                    self.offset = self.offset.saturating_sub(3)
                }
                _ => {}
            }
            return true;
        }
        if help {
            self.help(focus);
            return true;
        }
        if git && !focus.modal() {
            self.git();
            return true;
        }
        false
    }
    pub fn home(&mut self, f: &mut Frame, rect: Rect, focus: Focus) {
        self.links.clear();
        if !self.welcome || rect.is_empty() {
            return;
        }
        f.render_widget(Clear, rect);
        f.render_widget(Block::default().style(ui::theme().editor), rect);
        if self.page.is_some() || (focus.modal() && focus != Focus::Menu) {
            return;
        }
        if rect.height < 5 || rect.width < 26 {
            let text = if rect.width >= 20 {
                "i Escribir  F3 Abrir"
            } else if rect.width >= 10 {
                "i Escribir"
            } else {
                "i"
            };
            f.render_widget(Span::styled(text, ui::theme().accent), rect);
            return;
        }
        let width = rect.width.min(62);
        let x = rect.x + (rect.width - width) / 2;
        let top = rect.y + rect.height.saturating_sub(13) / 2;
        let line = |y| Rect::new(x, y, width, 1);
        f.render_widget(
            Paragraph::new(format!(" VisualVim   /   {}", name(&self.root)))
                .style(ui::theme().section),
            line(top),
        );
        if rect.height >= 10 {
            f.render_widget(
                Span::styled(
                    ui::middle(&self.root.display().to_string(), width as usize),
                    ui::theme().secondary,
                ),
                line(top + 1),
            );
        }
        let mut y = top + if rect.height >= 10 { 3 } else { 1 };
        for &(key, shortcut, text) in START {
            if y >= rect.bottom() {
                break;
            }
            let r = line(y);
            let text = if width < 45 {
                match key {
                    Key::F(2) => "Proyecto y perfil",
                    Key::F(6) => "Tareas .NET",
                    Key::Char('g') => "Cambios de Git",
                    Key::Char('t') => "Tema de color",
                    Key::Char('h') => "Ayuda",
                    _ => text,
                }
            } else {
                text
            };
            self.links.push((r, key));
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled(format!(" {shortcut:<8}"), ui::theme().accent),
                    Span::raw(text),
                ]))
                .style(ui::theme().panel),
                r,
            );
            y += 1;
        }
        if y + 1 < rect.bottom() {
            self.links.push((line(y + 1), Key::Char('i')));
            f.render_widget(
                Span::styled(" i  Escribir en un documento nuevo", ui::theme().secondary),
                line(y + 1),
            );
        }
    }
    pub fn render(&mut self, f: &mut Frame) {
        let Some(page) = self.page else { return };
        let area = f.area();
        let w = area.width.min(if page == Focus::Git { 100 } else { 70 });
        let h = area
            .height
            .saturating_sub(1)
            .min(24)
            .min(self.rows.len() as u16 + 2);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let footer = if page == Focus::Git {
            " ↑↓ recorrer · r actualizar · Esc cerrar "
        } else {
            " ↑↓ recorrer · Esc volver "
        };
        let block = ui::popup(&self.title).title_bottom(footer);
        let inner = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        self.offset = self
            .offset
            .min(self.rows.len().saturating_sub(inner.height as usize));
        for (i, s) in self
            .rows
            .iter()
            .skip(self.offset)
            .take(inner.height as usize)
            .enumerate()
        {
            let r = Rect::new(inner.x, inner.y + i as u16, inner.width, 1);
            let style = if page == Focus::Git && i + self.offset == 0 {
                ui::theme().section
            } else {
                ui::theme().panel
            };
            f.render_widget(Block::default().style(style), r);
            let text = ui::middle(s, inner.width.saturating_sub(2) as usize);
            if page == Focus::Help
                && let Some((key, desc)) = text.split_once("  ")
            {
                f.render_widget(
                    Line::from(vec![
                        Span::styled(format!(" {key}  "), ui::theme().accent),
                        Span::raw(desc.to_owned()),
                    ]),
                    r,
                );
            } else {
                f.render_widget(Span::styled(format!(" {text}"), style), r);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn welcome_buttons_stay_in_bounds_and_use_the_keyboard_actions() {
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut guide = Guide::new(PathBuf::from("Api"), true, tx);
        for (w, h) in [
            (1, 1),
            (20, 4),
            (25, 4),
            (26, 5),
            (52, 8),
            (80, 20),
            (120, 32),
        ] {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            term.draw(|f| guide.home(f, f.area(), Focus::Editor))
                .unwrap();
            for (r, _) in &guide.links {
                assert!(r.right() <= w && r.bottom() <= h);
            }
            if w < 26 || h < 5 {
                assert_eq!(term.backend().buffer()[(0, 0)].symbol(), "i");
                assert!(guide.links.is_empty());
            }
            if w >= 52 {
                let key = guide.links[0].1;
                assert_eq!(
                    Guide::shortcut(key),
                    Event::Key(KeyEvent::new(Key::F(3), Mods::NONE))
                );
                assert_eq!(
                    Guide::shortcut(Key::Char('h')),
                    Event::Key(KeyEvent::new(Key::Char('h'), Mods::ALT))
                );
            }
        }
    }
    #[test]
    fn late_git_response_does_not_replace_help() {
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut guide = Guide::new(PathBuf::new(), false, tx);
        guide.help(Focus::Tasks);
        guide.result(0, vec!["Git".into()]);
        assert!(guide.rows.iter().any(|line| line.contains("Hot Reload")));
        assert_eq!(guide.page(), Some(Focus::Help));
    }
}
