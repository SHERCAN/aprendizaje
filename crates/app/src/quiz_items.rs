//! Construcción del banco de 5 retos de la prueba de dominio.
//!
//! Los ítems se derivan del currículo y rotan según el número de intento para
//! que reintentar no repita exactamente la misma prueba.

use lectura_domain::models::{Module, ModuleFile, Word};
use lectura_domain::text::normalize;

#[derive(Clone, Debug)]
pub enum QuizItem {
    InitialVowel {
        word: Word,
        options: Vec<String>,
        correct: String,
    },
    VowelToImage {
        vowel: String,
        options: Vec<Word>,
        correct_id: String,
    },
    WordToImage {
        word: Word,
        options: Vec<Word>,
        correct_id: String,
    },
    MissingSyllable {
        word: Word,
        missing: usize,
        options: Vec<String>,
        correct: String,
    },
    AudioToWord {
        audio_text: String,
        options: Vec<String>,
        correct: String,
    },
}

impl QuizItem {
    pub fn is_correct(&self, choice: &str) -> bool {
        match self {
            QuizItem::InitialVowel { correct, .. } => normalize(choice) == normalize(correct),
            QuizItem::VowelToImage { correct_id, .. } => choice == correct_id,
            QuizItem::WordToImage { correct_id, .. } => choice == correct_id,
            QuizItem::MissingSyllable { correct, .. } => normalize(choice) == normalize(correct),
            QuizItem::AudioToWord { correct, .. } => normalize(choice) == normalize(correct),
        }
    }

    /// Sílabas cuyo dominio se actualiza al resolver este ítem.
    pub fn practice_syllables(&self) -> Vec<String> {
        match self {
            QuizItem::InitialVowel { correct, .. } => vec![correct.clone()],
            QuizItem::VowelToImage { vowel, .. } => vec![vowel.clone()],
            QuizItem::WordToImage { word, .. } => word.syllables.clone(),
            QuizItem::MissingSyllable { correct, .. } => vec![correct.clone()],
            QuizItem::AudioToWord { .. } => Vec::new(),
        }
    }
}

pub fn build_quiz(module_file: &ModuleFile, attempt: u32) -> Vec<QuizItem> {
    let module = &module_file.module;
    if module.id == "m00" {
        build_vowel_quiz(module, attempt as usize)
    } else {
        build_word_quiz(module, attempt as usize)
    }
}

fn build_vowel_quiz(module: &Module, attempt: usize) -> Vec<QuizItem> {
    let words = &module.words;
    let mut items = Vec::new();
    if words.is_empty() {
        return items;
    }

    let vowels = ["a", "e", "i", "o", "u"].map(String::from).to_vec();

    for offset in 0..3 {
        let word = &words[(attempt + offset) % words.len()];
        items.push(QuizItem::InitialVowel {
            word: word.clone(),
            options: vowels.clone(),
            correct: word
                .initial_sound
                .clone()
                .unwrap_or_else(|| "a".to_string()),
        });
    }

    for offset in 0..2 {
        let word = &words[(attempt + 2 + offset * 2) % words.len()];
        let options = vowel_image_options(word, words, attempt + offset);
        items.push(QuizItem::VowelToImage {
            vowel: word
                .initial_sound
                .clone()
                .unwrap_or_else(|| "a".to_string()),
            options,
            correct_id: word.id.clone(),
        });
    }

    items
}

fn build_word_quiz(module: &Module, attempt: usize) -> Vec<QuizItem> {
    let words = &module.words;
    let mut items = Vec::new();
    if words.is_empty() {
        return items;
    }

    for offset in 0..2 {
        let word = &words[(attempt + offset * 3) % words.len()];
        let missing = if word.syllables.is_empty() {
            0
        } else {
            (attempt + offset + 1) % word.syllables.len()
        };
        items.push(missing_syllable_item(word, missing, attempt + offset));
    }

    for offset in 0..2 {
        let word = &words[(attempt + 2 + offset * 2) % words.len()];
        items.push(word_to_image_item(word, words, attempt + offset));
    }

    if let Some(pseudo) = module
        .pseudowords
        .get(attempt % module.pseudowords.len().max(1))
    {
        let mut options = Vec::new();
        push_unique(&mut options, &pseudo.text);
        for candidate in module.pseudowords.iter() {
            push_unique(&mut options, &candidate.text);
            if options.len() >= 3 {
                break;
            }
        }
        for word in words {
            push_unique(&mut options, &word.text);
            if options.len() >= 3 {
                break;
            }
        }
        rotate(&mut options, attempt);
        items.push(QuizItem::AudioToWord {
            audio_text: pseudo.text.clone(),
            options,
            correct: pseudo.text.clone(),
        });
    }

    items
}

fn missing_syllable_item(word: &Word, missing: usize, salt: usize) -> QuizItem {
    let correct = word.syllables.get(missing).cloned().unwrap_or_default();

    let mut options = Vec::new();
    push_unique(&mut options, &correct);
    for distractor in &word.syllable_distractors {
        push_unique(&mut options, distractor);
        if options.len() >= 3 {
            break;
        }
    }

    // Si la palabra no declara suficientes distractores, se completa con las
    // sílabas de la propia palabra (no ideal, pero nunca deja el ítem vacío).
    for syllable in &word.syllables {
        push_unique(&mut options, syllable);
        if options.len() >= 3 {
            break;
        }
    }

    rotate(&mut options, salt);
    QuizItem::MissingSyllable {
        word: word.clone(),
        missing,
        options,
        correct,
    }
}

fn word_to_image_item(word: &Word, all: &[Word], salt: usize) -> QuizItem {
    QuizItem::WordToImage {
        word: word.clone(),
        options: image_options(word, all, salt),
        correct_id: word.id.clone(),
    }
}

pub(crate) fn image_options(word: &Word, all: &[Word], salt: usize) -> Vec<Word> {
    let mut options = vec![word.clone()];

    for distractor in &word.image_distractors {
        if let Some(candidate) = all.iter().find(|w| w.id == distractor.word)
            && !options.iter().any(|w| w.id == candidate.id)
        {
            options.push(candidate.clone());
        }
        if options.len() >= 3 {
            break;
        }
    }

    for candidate in all {
        if !options.iter().any(|w| w.id == candidate.id) {
            options.push(candidate.clone());
        }
        if options.len() >= 3 {
            break;
        }
    }

    options.truncate(3);
    rotate(&mut options, salt);
    options
}

pub(crate) fn vowel_image_options(word: &Word, all: &[Word], salt: usize) -> Vec<Word> {
    let vowel = word.initial_sound.clone().unwrap_or_default();
    let mut options = vec![word.clone()];

    for candidate in all {
        if candidate.id != word.id
            && candidate.initial_sound.as_deref() != Some(vowel.as_str())
            && !options.iter().any(|w| w.id == candidate.id)
        {
            options.push(candidate.clone());
        }
        if options.len() >= 3 {
            break;
        }
    }

    for candidate in all {
        if !options.iter().any(|w| w.id == candidate.id) {
            options.push(candidate.clone());
        }
        if options.len() >= 3 {
            break;
        }
    }

    options.truncate(3);
    rotate(&mut options, salt);
    options
}

fn push_unique(options: &mut Vec<String>, candidate: &str) {
    if !options
        .iter()
        .any(|existing| normalize(existing) == normalize(candidate))
    {
        options.push(candidate.to_string());
    }
}

fn rotate<T>(options: &mut [T], by: usize) {
    if !options.is_empty() {
        options.rotate_left(by % options.len());
    }
}
