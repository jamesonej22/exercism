use std::collections::HashSet;

fn get_sorted_word(word: &str) -> Vec<char> {
    let mut word_chars: Vec<char> = word.chars().collect();
    word_chars.sort_unstable();
    word_chars
}

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &'a [&str]) -> HashSet<&'a str> {
    let word_lowercase = word.to_lowercase();
    let mut word_sorted: Vec<char> = word_lowercase.chars().collect();
    word_sorted.sort_unstable();

    possible_anagrams
        .iter()
        .filter(|candidate| {
            let candidate_lowercase = candidate.to_lowercase();
            candidate_lowercase.len() == word_lowercase.len()
                && candidate_lowercase != word_lowercase
                && word_sorted == get_sorted_word(&candidate_lowercase)
        })
        .copied()
        .collect()
}
