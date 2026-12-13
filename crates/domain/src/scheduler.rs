//! Repaso espaciado ligero por sílaba (cajas Leitner de 1 a 5).

use crate::models::{Profile, SyllableMastery};
use crate::text::normalize;

pub const MIN_BOX: u8 = 1;
pub const MAX_BOX: u8 = 5;
/// Una sílaba se considera dominada a partir de la caja 4.
pub const MASTERED_BOX: u8 = 4;

/// Registra un acierto o un error de una sílaba.
///
/// Un error nunca baja de la caja 1 y el niño no recibe un mensaje negativo.
pub fn record_syllable(profile: &mut Profile, syllable: &str, correct: bool, lesson: u32) {
    let key = normalize(syllable);
    let entry = profile.syllables.entry(key).or_default();

    entry.seen = entry.seen.saturating_add(1);
    entry.last_lesson = lesson;
    if correct {
        entry.correct = entry.correct.saturating_add(1);
        entry.box_level = entry.box_level.saturating_add(1).min(MAX_BOX);
    } else {
        entry.box_level = entry.box_level.saturating_sub(1).max(MIN_BOX);
    }
}

/// Sílabas de las cajas 1–3 que conviene repasar, priorizando las menos recientes.
pub fn review_syllables(profile: &Profile, limit: usize) -> Vec<String> {
    let mut candidates: Vec<(&String, &SyllableMastery)> = profile
        .syllables
        .iter()
        .filter(|(_, m)| m.box_level < MASTERED_BOX)
        .collect();

    candidates.sort_by_key(|(_, m)| (m.last_lesson, m.box_level));
    candidates
        .into_iter()
        .take(limit)
        .map(|(syllable, _)| syllable.clone())
        .collect()
}

/// Sílabas que necesitan práctica (cajas 1 y 2), para la zona adulta.
pub fn weak_syllables(profile: &Profile) -> Vec<String> {
    let mut weak: Vec<(&String, &SyllableMastery)> = profile
        .syllables
        .iter()
        .filter(|(_, m)| m.box_level <= 2)
        .collect();
    weak.sort_by_key(|(_, m)| (m.box_level, m.last_lesson));
    weak.into_iter().map(|(s, _)| s.clone()).collect()
}

/// Sílabas dominadas (cajas 4 y 5).
pub fn mastered_syllables(profile: &Profile) -> Vec<String> {
    let mut mastered: Vec<(&String, &SyllableMastery)> = profile
        .syllables
        .iter()
        .filter(|(_, m)| m.box_level >= MASTERED_BOX)
        .collect();
    mastered.sort_by_key(|(s, _)| (*s).clone());
    mastered.into_iter().map(|(s, _)| s.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile::new("p1", "Sofía", "gato")
    }

    #[test]
    fn correct_answers_raise_the_box() {
        let mut p = profile();
        for _ in 0..3 {
            record_syllable(&mut p, "ma", true, 1);
        }
        assert_eq!(p.syllables["ma"].box_level, 4);
        assert_eq!(p.syllables["ma"].correct, 3);
    }

    #[test]
    fn errors_never_drop_below_box_one() {
        let mut p = profile();
        record_syllable(&mut p, "pa", true, 1);
        record_syllable(&mut p, "pa", false, 2);
        record_syllable(&mut p, "pa", false, 3);
        assert_eq!(p.syllables["pa"].box_level, 1);
        assert_eq!(p.syllables["pa"].seen, 3);
    }

    #[test]
    fn box_never_exceeds_max() {
        let mut p = profile();
        for _ in 0..20 {
            record_syllable(&mut p, "sa", true, 1);
        }
        assert_eq!(p.syllables["sa"].box_level, MAX_BOX);
    }

    #[test]
    fn review_prioritizes_oldest_weak_syllables() {
        let mut p = profile();
        record_syllable(&mut p, "ma", false, 5);
        record_syllable(&mut p, "pa", false, 2);
        record_syllable(&mut p, "sa", true, 9);
        assert_eq!(review_syllables(&p, 2), vec!["pa", "ma"]);
    }

    #[test]
    fn accents_are_normalized_when_recording() {
        let mut p = profile();
        record_syllable(&mut p, "má", true, 1);
        assert!(p.syllables.contains_key("ma"));
    }
}
