//! Utilidades de texto para comparar grafemas, sílabas y palabras.

/// Devuelve el texto en minúsculas y sin tildes ni diéresis.
///
/// La `ñ` se conserva como grafema propio: no debe confundirse con `n` hasta
/// que el módulo correspondiente la introduzca.
pub fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            other => other,
        })
        .collect()
}

/// Letras (sin contar signos ni espacios) del texto normalizado.
pub fn letters(text: &str) -> Vec<char> {
    normalize(text)
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

/// Divide una frase en palabras, eliminando puntuación.
pub fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| {
                !c.is_alphanumeric()
                    && c != 'ñ'
                    && c != 'á'
                    && c != 'é'
                    && c != 'í'
                    && c != 'ó'
                    && c != 'ú'
            })
            .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Sílabas concatenadas, normalizadas, para comparar con el texto de la palabra.
pub fn syllables_match(text: &str, syllables: &[String]) -> bool {
    normalize(&syllables.concat()) == normalize(text)
}

/// Palabra decodificable con los grafemas disponibles.
pub fn is_decodable_with(text: &str, available: &[char]) -> bool {
    letters(text)
        .into_iter()
        .all(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u') || available.contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_removes_accents_but_keeps_enye() {
        assert_eq!(normalize("Mamá"), "mama");
        assert_eq!(normalize("Piña"), "piña");
        assert_eq!(normalize("PINGÜINO"), "pinguino");
    }

    #[test]
    fn words_strip_punctuation() {
        assert_eq!(words("Mamá ama a papá."), vec!["mamá", "ama", "a", "papá"]);
    }

    #[test]
    fn syllables_must_match_text() {
        let sylls = vec!["me".to_string(), "sa".to_string()];
        assert!(syllables_match("mesa", &sylls));
        assert!(!syllables_match("mes", &sylls));
    }
}
