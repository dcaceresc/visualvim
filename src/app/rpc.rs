use super::{App, Update};
use crate::i18n::tr;
use crate::{config, ui::bars, ui::dialogs::files, ui::dialogs::recovery, ui::editor::navigation};
use rmpv::Value;
use std::io;
const DOCUMENT: u64 = 30;
const CLOSING: u64 = 31;

impl App {
    pub(super) fn rpc(&mut self, msg: Value, dirty: bool) -> io::Result<Update> {
        if msg[0].as_u64() == Some(1) {
            self.reply(&msg);
            return Ok(Update::Draw);
        }
        match msg[1].as_str() {
            Some("vv_save_unnamed") => {
                self.saving_all = true;
                self.files
                    .start(files::Action::SaveAs, &self.root, None, &self.tx);
            }
            Some("vv_map") => {
                self.codemap.update(&msg[2][0]);
            }
            Some("vv_symbols") => {
                self.symbols.update(&msg[2][0]);
            }
            Some("vv_status") => {
                self.symbols.line = msg[2][0][0].as_u64().unwrap_or(1);
                self.document = bars::Document::parse(&msg[2][0]);
            }
            Some("vv_completion") => {
                self.nav.completing = msg[2][0].as_bool().unwrap_or(false);
            }
            Some("vv_backup_error") => {
                self.nav.warning = Some(tr("No se pudo generar la copia de recuperación").into());
            }
            Some("vv_backup") => {
                let data = &msg[2][0];
                if let Some(id) = data[0].as_u64() {
                    if let Err(err) = self.recovery.store.update(id, data[1].as_str()) {
                        self.editor
                            .lua(None, "VisualVimRetryBackup(...)", vec![id.into()])?;
                        self.nav.warning = Some(tr_format!(
                            "Error de copia de recuperación: {err}",
                            "Recovery backup error: {err}"
                        ));
                    } else {
                        return Ok(Update::Idle);
                    }
                }
            }
            Some("vv_ready") => {
                if self.session["tabs"]
                    .as_array()
                    .is_some_and(|t| !t.is_empty())
                {
                    self.editor.lua(
                        None,
                        "VisualVimRestore(...)",
                        vec![self.session.to_string().into()],
                    )?;
                } else {
                    self.recovery.ready = true;
                }
            }
            Some("vv_session") => {
                if self.prefs["session"] == true
                    && let Some(path) = &self.session_path
                    && let Some(raw) = msg[2][0].as_str()
                    && let Ok(views) =
                        serde_json_lenient::from_str::<serde_json_lenient::Value>(raw)
                {
                    config::save(
                        path,
                        &serde_json_lenient::json!({
                            "version": 1, "root": self.root, "tabs": self.nav.session_tabs(&self.root),
                            "views": views, "tree": self.prefs["panels"] != true || self.nav.tree.visible
                        }),
                    )?;
                }
                return Ok(Update::Idle);
            }
            Some("vv_restored") => {
                self.nav.restore_order(&self.session["tabs"]);
                self.recovery.ready = true;
            }
            Some("vv_tabs") => {
                self.nav.groups = msg[2][1].as_u64().unwrap_or_default();
                self.nav.tabs(&msg[2][0]);
                self.guide.welcome &= self.nav.untitled();
            }
            Some("vv_points") => self.tasks.update_points(&msg[2][0]),
            Some("vv_git") => self.guide.refresh_git(),
            Some("vv_refresh") => {
                if self.nav.tree.changed() {
                    self.nav.tree.refresh();
                } else if !dirty {
                    return Ok(Update::Idle);
                }
            }

            Some("nvim_error_event") => return Err(io::Error::other(msg[2].to_string())),
            Some("redraw") if self.grid.update(&msg[2]) => {}
            // Polling consumes the last DAP update even on a partial redraw.
            _ if !dirty => return Ok(Update::Idle),
            _ => {}
        }
        Ok(Update::Draw)
    }

    fn reply(&mut self, msg: &Value) {
        match msg[1].as_u64() {
            Some(DOCUMENT | CLOSING) => {
                if !msg[2].is_nil() {
                    if msg[1].as_u64() == Some(CLOSING) {
                        self.next_workspace = None;
                    }
                    self.saving_all = false;
                    let error = msg[2][1].as_str().unwrap_or(tr("Error de archivo"));
                    let line = error.lines().next().unwrap_or(error);
                    let detail = line
                        .rsplit_once(".lua:")
                        .and_then(|(_, msg)| msg.split_once(": "));
                    self.nav.warning = Some(detail.map_or(line, |(_, text)| text).into());
                } else if msg[3].as_bool() == Some(true) && self.saving_all {
                    self.saving_all = false;
                    self.files.request =
                        Some(files::Request::Editor("save_all", Default::default()));
                }
            }

            Some(navigation::FILE) => {
                if !msg[2].is_nil() {
                    let err = msg[2][1]
                        .as_str()
                        .unwrap_or(tr("Error al abrir el archivo"));
                    self.nav.warning = Some(
                        err.lines()
                            .next()
                            .unwrap_or(err)
                            .rsplit(": ")
                            .next()
                            .unwrap_or(err)
                            .to_owned(),
                    );
                }
            }

            Some(recovery::RESTORE) => {
                self.recovery.restored(msg[3].as_u64());
                if msg[3].is_u64() {
                    self.guide.welcome = false;
                }
            }

            _ => self.tasks.reply(msg),
        }
    }

    pub(super) fn process_files(&mut self) -> io::Result<()> {
        if let Some(request) = self.files.request.take() {
            use files::Request;
            let command = match request {
                Request::Create(path, template) => {
                    self.files.create(path, template, &self.tx);
                    None
                }
                Request::Switch(ws) => {
                    self.next_workspace = Some(ws);
                    Some(("exit", Default::default()))
                }
                Request::Editor(cmd, path) => Some((cmd, path)),
            };
            if let Some((cmd, path)) = command {
                if cmd == "open" {
                    self.guide.welcome = false;
                    self.nav.tree.focus = false;
                    self.tasks.release_focus();
                }
                let args = vec![
                    Value::from(cmd),
                    Value::from(path.to_string_lossy().as_ref()),
                ];
                self.editor.lua(
                    Some(if cmd == "exit" { CLOSING } else { DOCUMENT }),
                    "return VisualVimDocument(...)",
                    args,
                )?;
            }
        }

        Ok(())
    }

    pub(super) fn sync_debugger(&mut self) -> io::Result<()> {
        let verified = self
            .tasks
            .runner
            .output
            .lock()
            .unwrap()
            .debug
            .verified
            .take();
        if let Some(points) = verified {
            let entries = points
                .into_iter()
                .map(|(path, lines)| {
                    (
                        Value::from(path),
                        Value::Array(lines.into_iter().map(Value::from).collect()),
                    )
                })
                .collect();
            self.editor
                .lua(None, "VisualVimVerified(...)", vec![Value::Map(entries)])?;
        }
        if let Some(args) = self.tasks.cursor() {
            self.editor
                .lua(Some(2), "return VisualVimDebugCursor(...)", args)?;
        }

        Ok(())
    }
}
