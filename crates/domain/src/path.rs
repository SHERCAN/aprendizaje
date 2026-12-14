//! Ruta didáctica secuencial.
//!
//! La app no presenta "módulos" al niño: convierte todo el currículo en una
//! sola lista de niveles ordenados. Cada nivel trabaja una palabra y se juega
//! de principio a fin sin volver al menú.
//!
//! El identificador del nivel es estable (`<módulo>/<palabra>`) porque es lo
//! que se guarda en el progreso para saber por dónde va el niño.

use crate::curriculum::mvp_modules;
use crate::models::Word;
use std::sync::OnceLock;

/// Qué destreza trabaja el nivel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelKind {
    /// Módulo 0: reconocer el sonido inicial (una vocal).
    InitialSound,
    /// Armar la palabra con sus sílabas.
    BuildWord,
}

/// Un nivel jugable: una palabra dentro de una ruta única y continua.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub id: String,
    /// Posición 1-based en la ruta completa (lo que ve el niño).
    pub number: usize,
    pub module_id: String,
    pub module_title: String,
    pub word: Word,
    pub kind: LevelKind,
}

impl Level {
    /// Piezas que el niño debe colocar, en orden.
    pub fn targets(&self) -> Vec<String> {
        match self.kind {
            LevelKind::InitialSound => self
                .word
                .initial_sound
                .clone()
                .filter(|sound| !sound.is_empty())
                .map(|sound| vec![sound])
                .unwrap_or_default(),
            LevelKind::BuildWord => self.word.syllables.clone(),
        }
    }

    /// Texto corto para el mapa del camino.
    pub fn label(&self) -> &str {
        &self.word.text
    }
}

static PATH: OnceLock<Vec<Level>> = OnceLock::new();

/// Todos los niveles del MVP, en orden. Se calcula una sola vez.
pub fn learning_path() -> &'static [Level] {
    PATH.get_or_init(|| {
        let mut levels = Vec::new();
        for module_file in mvp_modules() {
            let module = &module_file.module;
            for word in &module.words {
                let kind = if word.decodable && !word.syllables.is_empty() {
                    LevelKind::BuildWord
                } else {
                    LevelKind::InitialSound
                };
                levels.push(Level {
                    id: format!("{}/{}", module.id, word.id),
                    number: levels.len() + 1,
                    module_id: module.id.clone(),
                    module_title: module.title.clone(),
                    word: word.clone(),
                    kind,
                });
            }
        }
        levels
    })
    .as_slice()
}

/// Índice del nivel con ese identificador.
pub fn level_index(id: &str) -> Option<usize> {
    learning_path().iter().position(|level| level.id == id)
}

/// Nivel que sigue a un índice dado.
pub fn next_level(index: usize) -> Option<&'static Level> {
    learning_path().get(index + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_covers_every_word_in_order() {
        let expected: usize = mvp_modules()
            .iter()
            .map(|module| module.module.words.len())
            .sum();
        assert_eq!(learning_path().len(), expected);
        assert_eq!(learning_path()[0].number, 1);
        assert_eq!(
            learning_path().last().unwrap().number,
            learning_path().len()
        );
    }

    #[test]
    fn level_ids_are_unique_and_resolvable() {
        let mut ids = std::collections::BTreeSet::new();
        for level in learning_path() {
            assert!(ids.insert(level.id.clone()), "id repetido: {}", level.id);
            assert_eq!(level_index(&level.id), Some(level.number - 1));
        }
    }

    #[test]
    fn vowel_module_works_the_initial_sound() {
        let first = &learning_path()[0];
        assert_eq!(first.kind, LevelKind::InitialSound);
        assert_eq!(first.targets(), vec!["a"]);
    }

    #[test]
    fn consonant_modules_are_built_with_syllables() {
        let mesa = learning_path()
            .iter()
            .find(|level| level.word.id == "mesa")
            .unwrap();
        assert_eq!(mesa.kind, LevelKind::BuildWord);
        assert_eq!(mesa.targets(), vec!["me".to_string(), "sa".to_string()]);
    }

    #[test]
    fn next_level_advances_until_the_end() {
        let last = learning_path().len() - 1;
        assert!(next_level(0).is_some());
        assert!(next_level(last).is_none());
    }
}
