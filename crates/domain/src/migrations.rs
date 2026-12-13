//! Migraciones y validación del progreso exportado.

use crate::models::{PROGRESS_SCHEMA_VERSION, PersistedData};
use serde_json::Value;
use std::fmt;

#[derive(Debug)]
pub enum ProgressError {
    InvalidJson(String),
    UnsupportedVersion(u32),
    InvalidSchema(String),
}

impl fmt::Display for ProgressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProgressError::InvalidJson(e) => write!(f, "JSON inválido: {e}"),
            ProgressError::UnsupportedVersion(v) => {
                write!(f, "Versión de esquema no soportada: {v}")
            }
            ProgressError::InvalidSchema(e) => write!(f, "Esquema inválido: {e}"),
        }
    }
}

impl std::error::Error for ProgressError {}

impl From<serde_json::Error> for ProgressError {
    fn from(value: serde_json::Error) -> Self {
        ProgressError::InvalidJson(value.to_string())
    }
}

/// Parsea y migra un archivo de progreso exportado.
///
/// Un archivo corrupto o de una versión desconocida nunca sobrescribe los datos
/// existentes: el llamador debe mostrar el error y conservar el estado actual.
pub fn parse_progress(json: &str) -> Result<PersistedData, ProgressError> {
    let value: Value = serde_json::from_str(json)?;
    let version = value
        .get("schema_version")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;

    if version > PROGRESS_SCHEMA_VERSION {
        return Err(ProgressError::UnsupportedVersion(version));
    }

    let migrated = migrate(value, version)?;
    let mut data: PersistedData = serde_json::from_value(migrated)?;
    data.schema_version = PROGRESS_SCHEMA_VERSION;
    Ok(data)
}

fn migrate(mut value: Value, from: u32) -> Result<Value, ProgressError> {
    // v1 es la primera versión pública. Las migraciones futuras se encadenan
    // aquí y cada una debe venir acompañada de su prueba.
    let mut version = from;
    while version < PROGRESS_SCHEMA_VERSION {
        match version {
            0 => {
                // Documento sin versión: se asume v1 si tiene la forma esperada.
                if value.get("profiles").is_none() {
                    return Err(ProgressError::InvalidSchema(
                        "faltan perfiles en el documento".into(),
                    ));
                }
                version = 1;
            }
            other => {
                return Err(ProgressError::UnsupportedVersion(other));
            }
        }
    }
    if let Some(obj) = value.as_object_mut() {
        obj.insert(
            "schema_version".into(),
            Value::from(PROGRESS_SCHEMA_VERSION),
        );
        // Campos obligatorios que los documentos antiguos no incluían.
        obj.entry("app_version")
            .or_insert_with(|| Value::from(env!("CARGO_PKG_VERSION")));
        obj.entry("updated_at").or_insert_with(|| Value::from(""));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_export() {
        let json = r#"{
            "schema_version": 1,
            "app_version": "0.1.0",
            "profiles": [{
                "id": "p1",
                "display_name": "Sofía",
                "avatar": "gato"
            }]
        }"#;
        let data = parse_progress(json).expect("export válido");
        assert_eq!(data.profiles.len(), 1);
        assert_eq!(data.profiles[0].display_name, "Sofía");
    }

    #[test]
    fn rejects_a_newer_schema_without_touching_data() {
        let json = r#"{"schema_version": 99, "profiles": []}"#;
        match parse_progress(json) {
            Err(ProgressError::UnsupportedVersion(99)) => {}
            other => panic!("se esperaba versión no soportada, llegó {other:?}"),
        }
    }

    #[test]
    fn rejects_corrupt_json() {
        assert!(matches!(
            parse_progress("{not json"),
            Err(ProgressError::InvalidJson(_))
        ));
    }

    #[test]
    fn accepts_legacy_document_without_version() {
        let json = r#"{"profiles": []}"#;
        let data = parse_progress(json).expect("documento legado");
        assert_eq!(data.schema_version, PROGRESS_SCHEMA_VERSION);
    }
}
