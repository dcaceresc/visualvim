use crate::i18n::tr;
use serde_json_lenient::{Value, json};
use std::io;
pub const SECONDS: [u64; 5] = [1, 3, 5, 10, 30];

pub struct Setting {
    pub category: usize,
    pub key: &'static str,
    pub label: &'static str,
    pub note: &'static str,
    default: bool,
}
const fn option(
    category: usize,
    key: &'static str,
    label: &'static str,
    note: &'static str,
    default: bool,
) -> Setting {
    Setting {
        category,
        key,
        label,
        note,
        default,
    }
}
pub const ITEMS: &[Setting] = &[
    option(
        0,
        "number",
        "Números de línea",
        "Muestra el número de cada línea en el margen.",
        true,
    ),
    option(
        0,
        "relativenumber",
        "Números relativos",
        "Muestra la distancia a la línea del cursor.",
        false,
    ),
    option(
        0,
        "wrap",
        "Ajustar líneas largas",
        "Ajusta el texto al ancho de la ventana.",
        true,
    ),
    option(
        0,
        "list",
        "Caracteres invisibles",
        "Muestra tabulaciones y espacios finales.",
        false,
    ),
    option(
        0,
        "navigation",
        "Barra de navegación C#",
        "Muestra el tipo y el miembro del cursor.",
        true,
    ),
    option(
        0,
        "codemap",
        "Mapa de código",
        "Muestra la posición, los diagnósticos y los puntos de interrupción.",
        true,
    ),
    option(
        1,
        "theme",
        "Tema de color",
        "El selector rápido Alt+T usa el mismo tema.",
        false,
    ),
    option(
        1,
        "cursorline",
        "Resaltar línea activa",
        "Destaca la línea o su número según el tema.",
        true,
    ),
    option(
        2,
        "recovery",
        "Copias automáticas",
        "Guarda copias locales sin cifrar.",
        true,
    ),
    option(
        2,
        "interval",
        "Intervalo de copia",
        "Solo se copian los documentos modificados.",
        false,
    ),
    option(
        3,
        "session",
        "Restaurar sesión",
        "Recupera pestañas, grupos y cursores.",
        true,
    ),
    option(
        3,
        "panels",
        "Recordar paneles",
        "Recuerda si el explorador estaba visible.",
        true,
    ),
    option(
        1,
        "language",
        "Idioma / Language",
        "El idioma cambia al aceptar.",
        false,
    ),
];

pub fn normalized(data: &Value) -> Value {
    let mut result = json!({});
    for item in ITEMS {
        let key = item.key;
        result[key] = match key {
            "theme" => continue,
            "language" => if data[key] == "en" { "en" } else { "es" }.into(),
            "interval" => data[key]
                .as_u64()
                .filter(|s| SECONDS.contains(s))
                .unwrap_or(1)
                .into(),
            _ => data[key].as_bool().unwrap_or(item.default).into(),
        };
    }
    result
}

pub fn load() -> Value {
    let path = super::state_root().map(|root| root.join("settings.json"));
    normalized(&super::read_state(path.as_deref()))
}

pub fn save(data: &Value) -> io::Result<()> {
    let root =
        super::state_root().ok_or_else(|| io::Error::other(tr("sin carpeta de preferencias")))?;
    super::save(&root.join("settings.json"), data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_preferences_revert_individually() {
        let data = normalized(&json!({"interval":0,"session":"yes","wrap":false,"extra":3}));
        assert_eq!(data["interval"], 1);
        assert_eq!(data["language"], "es");
        assert_eq!(normalized(&json!({"language":"en"}))["language"], "en");
        assert_eq!(normalized(&json!({"language":"xx"}))["language"], "es");
        assert_eq!(data["session"], true);
        assert_eq!(data["wrap"], false);
        assert!(data.get("extra").is_none());
    }
}
