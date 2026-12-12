use std::collections::{HashMap, HashSet};

/// Maximum number of anagrams returned by [`Phrase::get_anagrams`].
const MAX_ANAGRAMS: usize = 10;

/// Letter multiplicities of a phrase, sorted by character.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LetterCounts {
    counts: Vec<(char, u32)>,
    total: u32,
}

impl LetterCounts {
    fn from_str(value: &str) -> Self {
        let mut chars: Vec<char> = value
            .to_lowercase()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        chars.sort_unstable();

        let mut counts: Vec<(char, u32)> = Vec::new();
        for c in chars {
            match counts.last_mut() {
                Some((last, counter)) if *last == c => *counter += 1,
                _ => counts.push((c, 1)),
            }
        }

        let total = counts.iter().map(|(_, counter)| counter).sum();
        Self { counts, total }
    }

    fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// Returns `true` when all letters of `other` (with their multiplicity)
    /// are available in `self`.
    fn contains(&self, other: &Self) -> bool {
        let mut self_counts = self.counts.iter().peekable();
        for (c, needed) in &other.counts {
            loop {
                match self_counts.peek() {
                    Some((available, _)) if available < c => {
                        self_counts.next();
                    }
                    _ => break,
                }
            }
            match self_counts.peek() {
                Some((available, count)) if available == c && count >= needed => {}
                _ => return false,
            }
        }
        true
    }

    /// Subtracts `other` from `self`. `other` must be contained in `self`.
    fn subtract(&mut self, other: &Self) {
        for (c, needed) in &other.counts {
            if let Ok(index) = self.counts.binary_search_by_key(c, |(letter, _)| *letter) {
                self.counts[index].1 -= needed;
            }
        }
        self.counts.retain(|(_, counter)| *counter > 0);
        self.total -= other.total;
    }

    fn add(&mut self, other: &Self) {
        for (c, extra) in &other.counts {
            match self.counts.binary_search_by_key(c, |(letter, _)| *letter) {
                Ok(index) => self.counts[index].1 += extra,
                Err(index) => self.counts.insert(index, (*c, *extra)),
            }
        }
        self.total += other.total;
    }
}

struct Word<'a> {
    original: &'a str,
    counts: LetterCounts,
}

/// Dictionary pre-processed for a single search, sorted and indexed by letter.
struct Dictionary<'a> {
    words: Vec<Word<'a>>,
    by_letter: HashMap<char, Vec<usize>>,
}

impl<'a> Dictionary<'a> {
    fn new(dictionary: &HashSet<&'a str>, phrase: &LetterCounts) -> Self {
        let mut originals: Vec<&'a str> = dictionary.iter().copied().collect();
        originals.sort_unstable();
        originals.dedup();

        let words: Vec<Word<'a>> = originals
            .into_iter()
            .map(|original| Word {
                original,
                counts: LetterCounts::from_str(original),
            })
            .filter(|word| !word.counts.is_empty() && phrase.contains(&word.counts))
            .collect();

        let mut by_letter: HashMap<char, Vec<usize>> = HashMap::new();
        for (index, word) in words.iter().enumerate() {
            for &(c, _) in &word.counts.counts {
                by_letter.entry(c).or_default().push(index);
            }
        }

        Self { words, by_letter }
    }

    /// Picks the remaining letter that occurs in the fewest words, which
    /// keeps the branching factor of the search as small as possible.
    fn rarest_letter(&self, remaining: &LetterCounts) -> Option<char> {
        remaining
            .counts
            .iter()
            .map(|(c, _)| *c)
            .min_by_key(|c| (self.by_letter.get(c).map_or(0, Vec::len), *c))
    }
}

struct Search<'a> {
    limit: usize,
    seen: HashSet<Vec<usize>>,
    anagrams: Vec<Vec<&'a str>>,
}

fn search_anagrams<'a>(
    dictionary: &Dictionary<'a>,
    remaining: &mut LetterCounts,
    current: &mut Vec<usize>,
    search: &mut Search<'a>,
) {
    if search.anagrams.len() >= search.limit {
        return;
    }

    if remaining.is_empty() {
        let mut key = current.clone();
        key.sort_unstable();
        if search.seen.insert(key) {
            let mut anagram: Vec<&'a str> = current
                .iter()
                .map(|&index| dictionary.words[index].original)
                .collect();
            anagram.sort_unstable();
            search.anagrams.push(anagram);
        }
        return;
    }

    // Every remaining letter must occur in at least one dictionary word.
    if !remaining
        .counts
        .iter()
        .all(|(c, _)| dictionary.by_letter.contains_key(c))
    {
        return;
    }

    let Some(letter) = dictionary.rarest_letter(remaining) else {
        return;
    };
    let Some(indices) = dictionary.by_letter.get(&letter) else {
        return;
    };

    for &index in indices {
        if search.anagrams.len() >= search.limit {
            return;
        }
        let word = &dictionary.words[index];
        if word.counts.total > remaining.total || !remaining.contains(&word.counts) {
            continue;
        }
        remaining.subtract(&word.counts);
        current.push(index);
        search_anagrams(dictionary, remaining, current, search);
        current.pop();
        remaining.add(&word.counts);
    }
}

#[derive(PartialEq, Debug, Clone, Eq)]
pub struct Phrase {
    word_counts: LetterCounts,
}

impl Phrase {
    pub fn new(original: &str) -> Self {
        Self {
            word_counts: LetterCounts::from_str(original),
        }
    }

    pub fn get_anagrams<'a>(&self, dictionary: &HashSet<&'a str>) -> Vec<Vec<&'a str>> {
        let dictionary = Dictionary::new(dictionary, &self.word_counts);
        if dictionary.words.is_empty() {
            return Vec::new();
        }

        let mut remaining = self.word_counts.clone();
        let mut current = Vec::new();
        let mut search = Search {
            limit: MAX_ANAGRAMS,
            seen: HashSet::new(),
            anagrams: Vec::new(),
        };
        search_anagrams(&dictionary, &mut remaining, &mut current, &mut search);
        search.anagrams
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn counts(value: &str) -> LetterCounts {
        LetterCounts::from_str(value)
    }

    #[test]
    fn it_counts_letters() {
        let phrase = Phrase::new("test");
        assert_eq!(
            phrase.word_counts.counts,
            vec![('e', 1), ('s', 1), ('t', 2)]
        );
        assert_eq!(phrase.word_counts.total, 4);
    }

    #[test]
    fn it_should_remove_space_and_lowercase() {
        assert_eq!(Phrase::new("Te St").word_counts, counts("test"));
    }

    #[test]
    fn it_detects_contained_letter_counts() {
        assert!(counts("test").contains(&counts("tet")));
        assert!(counts("test").contains(&counts("test")));
        assert!(!counts("test").contains(&counts("tzst")));
        assert!(!counts("test").contains(&counts("ttest")));
    }

    #[test]
    fn it_subtracts_and_restores_letter_counts() {
        let mut remaining = counts("test");
        let word = counts("tet");
        remaining.subtract(&word);
        assert_eq!(remaining, counts("s"));
        remaining.add(&word);
        assert_eq!(remaining, counts("test"));
    }

    #[test]
    fn it_gets_anagram() {
        let phrase = Phrase::new("Mattia Natali");
        let dictionary: HashSet<&'static str> =
            ["matita", "latina", "borsa", "ama", "latitanti"]
                .into_iter()
                .collect();
        let expected: Vec<Vec<&str>> = vec![vec!["ama", "latitanti"], vec!["latina", "matita"]];
        let mut anagrams = phrase.get_anagrams(&dictionary);
        anagrams.sort();
        assert_eq!(expected, anagrams);
    }

    #[test]
    fn it_finds_anagrams_using_all_letters() {
        let phrase = Phrase::new("abc");
        let dictionary: HashSet<&'static str> = ["ab", "c", "zz", "abcd"].into_iter().collect();
        assert_eq!(vec![vec!["ab", "c"]], phrase.get_anagrams(&dictionary));
    }

    #[test]
    fn it_does_not_return_duplicate_anagrams() {
        let phrase = Phrase::new("aaaa");
        let dictionary: HashSet<&'static str> = ["aa", "a"].into_iter().collect();
        let anagrams = phrase.get_anagrams(&dictionary);
        let unique: HashSet<&Vec<&str>> = anagrams.iter().collect();
        assert_eq!(unique.len(), anagrams.len());
    }

    #[test]
    fn it_is_deterministic_regardless_of_dictionary_order() {
        let phrase = Phrase::new("Mattia Natali");
        let first: HashSet<&'static str> =
            ["matita", "latina", "borsa", "ama", "latitanti"]
                .into_iter()
                .collect();
        let reversed: HashSet<&'static str> =
            ["latitanti", "ama", "borsa", "latina", "matita"]
                .into_iter()
                .collect();
        assert_eq!(phrase.get_anagrams(&first), phrase.get_anagrams(&reversed));
    }

    #[test]
    fn it_limits_the_number_of_anagrams() {
        let phrase = Phrase::new("aaabbb");
        let dictionary: HashSet<&'static str> =
            ["a", "b", "ab", "ba", "aa", "bb", "aaa", "bbb"]
                .into_iter()
                .collect();
        let anagrams = phrase.get_anagrams(&dictionary);
        assert!(!anagrams.is_empty());
        assert!(anagrams.len() <= MAX_ANAGRAMS);
    }

    #[test]
    fn it_ignores_whitespace_of_any_kind() {
        assert_eq!(Phrase::new("a\tb\nc  d").word_counts, counts("abcd"));
    }

    #[test]
    fn it_keeps_non_letter_characters() {
        assert_eq!(Phrase::new("L'Anatra").word_counts, counts("l'anatra"));
    }

    #[test]
    fn it_returns_no_anagrams_for_an_empty_phrase() {
        let dictionary: HashSet<&'static str> = ["a", "b"].into_iter().collect();
        assert!(Phrase::new("").get_anagrams(&dictionary).is_empty());
    }

    #[test]
    fn it_returns_no_anagrams_for_an_empty_dictionary() {
        let dictionary: HashSet<&'static str> = HashSet::new();
        assert!(Phrase::new("test").get_anagrams(&dictionary).is_empty());
    }

    #[test]
    fn it_ignores_words_that_cannot_be_part_of_the_phrase() {
        let phrase = Phrase::new("test");
        let dictionary: HashSet<&'static str> =
            ["test", "testing", "tesss", "tea"].into_iter().collect();
        assert_eq!(vec![vec!["test"]], phrase.get_anagrams(&dictionary));
    }

    #[test]
    fn it_finds_no_anagram_when_letters_cannot_be_completed() {
        let phrase = Phrase::new("abc");
        let dictionary: HashSet<&'static str> = ["ab", "bc"].into_iter().collect();
        assert!(phrase.get_anagrams(&dictionary).is_empty());
    }

    #[test]
    fn it_can_use_the_same_word_more_than_once() {
        let phrase = Phrase::new("abab");
        let dictionary: HashSet<&'static str> = ["ab"].into_iter().collect();
        assert_eq!(vec![vec!["ab", "ab"]], phrase.get_anagrams(&dictionary));
    }

    #[test]
    fn it_never_returns_more_than_the_limit_or_duplicates() {
        let phrase = Phrase::new("aaaabbbb");
        let dictionary: HashSet<&'static str> =
            ["a", "b", "aa", "bb", "ab", "aabb", "aaab", "bbba"]
                .into_iter()
                .collect();
        let anagrams = phrase.get_anagrams(&dictionary);
        assert!(anagrams.len() <= MAX_ANAGRAMS);
        let unique: HashSet<&Vec<&str>> = anagrams.iter().collect();
        assert_eq!(unique.len(), anagrams.len());
    }
}
