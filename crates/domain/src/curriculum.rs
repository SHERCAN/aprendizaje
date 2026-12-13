//! Carga del currículo del MVP.
//!
//! Los JSON se embeben en el binario para que la app funcione offline sin
//! peticiones de red ni problemas con la ruta base de GitHub Pages.

use crate::models::ModuleFile;
use std::sync::OnceLock;

static MVP_MODULES: OnceLock<Vec<ModuleFile>> = OnceLock::new();

const MODULE_SOURCES: &[&str] = &[
    include_str!("../../../assets/curriculum/es-419/m00.json"),
    include_str!("../../../assets/curriculum/es-419/m01.json"),
    include_str!("../../../assets/curriculum/es-419/m02.json"),
];

/// Módulos 0–2, ordenados por `order`.
pub fn mvp_modules() -> &'static [ModuleFile] {
    MVP_MODULES
        .get_or_init(|| {
            let mut modules: Vec<ModuleFile> = MODULE_SOURCES
                .iter()
                .map(|source| {
                    serde_json::from_str(source).expect("currículo embebido con JSON válido")
                })
                .collect();
            modules.sort_by_key(|m| m.module.order);
            modules
        })
        .as_slice()
}

pub fn module_by_id(id: &str) -> Option<&'static ModuleFile> {
    mvp_modules().iter().find(|m| m.module.id == id)
}

pub fn locale() -> &'static str {
    mvp_modules()
        .first()
        .map(|m| m.locale.as_str())
        .unwrap_or("es-419")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::syllables_match;

    #[test]
    fn loads_three_mvp_modules_in_order() {
        let ids: Vec<&str> = mvp_modules().iter().map(|m| m.module.id.as_str()).collect();
        assert_eq!(ids, vec!["m00", "m01", "m02"]);
    }

    #[test]
    fn every_word_has_consistent_syllables() {
        for module in mvp_modules() {
            for word in &module.module.words {
                assert!(
                    syllables_match(&word.text, &word.syllables),
                    "las sílabas de '{}' no reproducen su texto",
                    word.text
                );
            }
        }
    }

    #[test]
    fn every_mvp_word_has_an_illustration() {
        for module in mvp_modules() {
            for word in &module.module.words {
                assert!(!word.image.is_empty(), "'{}' sin ilustración", word.text);
                assert!(
                    !word.image_alt.is_empty(),
                    "'{}' sin texto alternativo",
                    word.text
                );
            }
        }
    }

    #[test]
    fn finds_a_module_by_id() {
        assert_eq!(module_by_id("m01").unwrap().module.order, 1);
        assert!(module_by_id("m99").is_none());
    }
}
