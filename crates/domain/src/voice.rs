//! Elección de la voz de modelado entre las que ofrece el navegador.
//!
//! Vive en el dominio (sin dependencias del navegador) para poder probarla con
//! `cargo test`. La app le pasa el idioma y si la voz está instalada en el
//! equipo; nunca se elige una voz que no hable español.

/// Variantes de español preferidas, de mayor a menor adecuación al público
/// (5 a 7 años, español latinoamericano).
const PREFERRED_SPANISH: &[&str] = &[
    "es-419", "es-mx", "es-us", "es-005", "es-ar", "es-bo", "es-cl", "es-co", "es-cr", "es-cu",
    "es-do", "es-ec", "es-gt", "es-hn", "es-ni", "es-pa", "es-pe", "es-pr", "es-py", "es-sv",
    "es-uy", "es-ve", "es-es",
];

fn normalize(lang: &str) -> String {
    lang.trim().to_lowercase().replace('_', "-")
}

/// `true` para etiquetas como `es`, `es-MX` o `es-419`.
pub fn is_spanish(lang: &str) -> bool {
    let lang = normalize(lang);
    lang == "es" || lang.starts_with("es-")
}

/// Índice de la mejor voz española de la lista.
///
/// La lista llega como pares `(idioma, instalada_en_el_equipo)`. Se ordena por
/// variante regional y, a igualdad, se prefiere una voz local porque funciona
/// sin conexión. Devuelve `None` si ninguna voz habla español.
pub fn best_spanish_voice(voices: &[(String, bool)]) -> Option<usize> {
    let mut best: Option<(u32, usize)> = None;

    for (index, (lang, local)) in voices.iter().enumerate() {
        let lang = normalize(lang);
        if !is_spanish(&lang) {
            continue;
        }

        let preference = PREFERRED_SPANISH
            .iter()
            .position(|candidate| lang == *candidate)
            .unwrap_or(99) as u32;
        let score = preference * 2 + u32::from(!local);

        if best.is_none_or(|(current, _)| score < current) {
            best = Some((score, index));
        }
    }

    best.map(|(_, index)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voices(list: &[(&str, bool)]) -> Vec<(String, bool)> {
        list.iter()
            .map(|(lang, local)| ((*lang).to_string(), *local))
            .collect()
    }

    #[test]
    fn ignores_languages_that_are_not_spanish() {
        assert_eq!(best_spanish_voice(&voices(&[("en-US", true)])), None);
        assert_eq!(best_spanish_voice(&[]), None);
        // "est" no es una etiqueta de español.
        assert!(!is_spanish("est"));
    }

    #[test]
    fn prefers_latin_american_spanish() {
        let list = voices(&[("es-ES", true), ("es-MX", true)]);
        assert_eq!(best_spanish_voice(&list), Some(1));
        assert_eq!(
            best_spanish_voice(&voices(&[("es-419", true), ("es-MX", true)])),
            Some(0)
        );
    }

    #[test]
    fn prefers_offline_voices_over_remote_ones() {
        let list = voices(&[("es-ES", false), ("es-MX", true)]);
        assert_eq!(best_spanish_voice(&list), Some(1));
        // A igual idioma, la voz local gana a la remota.
        assert_eq!(
            best_spanish_voice(&voices(&[("es-MX", false), ("es-MX", true)])),
            Some(1)
        );
    }

    #[test]
    fn accepts_short_and_underscore_tags() {
        assert_eq!(best_spanish_voice(&voices(&[("ES_mx", true)])), Some(0));
        assert_eq!(best_spanish_voice(&voices(&[("es", true)])), Some(0));
    }
}
