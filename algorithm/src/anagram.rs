use std::collections::{HashMap, HashSet};

/// Maximum number of anagrams returned by [`Phrase::get_anagrams`].
const MAX_ANAGRAMS: usize = 50;

/// Safety valve that keeps a search on a pathological phrase from running
/// forever. When it is exhausted, the anagrams found so far are returned.
const MAX_SEARCH_NODES: usize = 2_000_000;

/// Small deterministic PRNG (xorshift64*), used to randomize the search so
/// that repeated runs return different anagrams. Same seed, same results.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // splitmix64 finalizer: spreads similar seeds far apart.
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        Self(z | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            values.swap(i, j);
        }
    }
}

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
    exact: HashMap<Vec<(char, u32)>, Vec<usize>>,
}

impl<'a> Dictionary<'a> {
    fn new(dictionary: &HashSet<&'a str>, phrase: &LetterCounts, rng: &mut Rng) -> Self {
        let mut originals: Vec<&'a str> = dictionary.iter().copied().collect();
        originals.sort_unstable();
        originals.dedup();
        // The sort above makes the result independent from HashSet iteration
        // order; the shuffle makes each call return different anagrams.
        rng.shuffle(&mut originals);

        let words: Vec<Word<'a>> = originals
            .into_iter()
            .map(|original| Word {
                original,
                counts: LetterCounts::from_str(original),
            })
            .filter(|word| !word.counts.is_empty() && phrase.contains(&word.counts))
            .collect();

        let mut by_letter: HashMap<char, Vec<usize>> = HashMap::new();
        let mut exact: HashMap<Vec<(char, u32)>, Vec<usize>> = HashMap::new();
        for (index, word) in words.iter().enumerate() {
            for &(c, _) in &word.counts.counts {
                by_letter.entry(c).or_default().push(index);
            }
            exact.entry(word.counts.counts.clone()).or_default().push(index);
        }

        Self {
            words,
            by_letter,
            exact,
        }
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
    budget: usize,
    seen: HashSet<Vec<usize>>,
    anagrams: Vec<Vec<&'a str>>,
}

/// Records the current path as an anagram, skipping duplicates.
fn record<'a>(dictionary: &Dictionary<'a>, current: &[usize], search: &mut Search<'a>) {
    let mut key = current.to_vec();
    key.sort_unstable();
    if search.seen.insert(key) {
        let mut anagram: Vec<&'a str> = current
            .iter()
            .map(|&index| dictionary.words[index].original)
            .collect();
        anagram.sort_unstable();
        search.anagrams.push(anagram);
    }
}

fn search_anagrams<'a>(
    dictionary: &Dictionary<'a>,
    remaining: &mut LetterCounts,
    current: &mut Vec<usize>,
    max_words: usize,
    search: &mut Search<'a>,
) {
    if search.anagrams.len() >= search.limit || search.budget == 0 {
        return;
    }
    search.budget -= 1;

    if remaining.is_empty() {
        record(dictionary, current, search);
        return;
    }

    // Complete the anagram with a single word in O(1) instead of scanning
    // the whole dictionary for the last word of a combination.
    if current.len() < max_words {
        if let Some(indices) = dictionary.exact.get(&remaining.counts) {
            for &index in indices {
                if search.anagrams.len() >= search.limit {
                    return;
                }
                current.push(index);
                record(dictionary, current, search);
                current.pop();
            }
        }
    }

    if current.len() + 1 >= max_words {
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
        if search.anagrams.len() >= search.limit || search.budget == 0 {
            return;
        }
        let word = &dictionary.words[index];
        if word.counts.total > remaining.total || !remaining.contains(&word.counts) {
            continue;
        }
        remaining.subtract(&word.counts);
        current.push(index);
        search_anagrams(dictionary, remaining, current, max_words, search);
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

    /// Finds at most [`MAX_ANAGRAMS`] anagrams, preferring the ones made of
    /// the fewest words. `seed` controls the randomized search order: the
    /// same seed returns the same anagrams, different seeds other ones.
    pub fn get_anagrams<'a>(&self, dictionary: &HashSet<&'a str>, seed: u64) -> Vec<Vec<&'a str>> {
        let mut rng = Rng::new(seed);
        let dictionary = Dictionary::new(dictionary, &self.word_counts, &mut rng);
        if dictionary.words.is_empty() {
            return Vec::new();
        }

        let shortest_word = dictionary
            .words
            .iter()
            .map(|word| word.counts.total as usize)
            .min()
            .unwrap_or(1)
            .max(1);
        let max_words = (self.word_counts.total as usize / shortest_word).max(1);

        let mut search = Search {
            limit: MAX_ANAGRAMS,
            budget: MAX_SEARCH_NODES,
            seen: HashSet::new(),
            anagrams: Vec::new(),
        };

        // Iterative deepening: all 1-word anagrams come before 2-word ones,
        // which come before 3-word ones, and so on.
        for word_limit in 1..=max_words {
            if search.anagrams.len() >= search.limit || search.budget == 0 {
                break;
            }
            let mut remaining = self.word_counts.clone();
            let mut current = Vec::new();
            search_anagrams(&dictionary, &mut remaining, &mut current, word_limit, &mut search);
        }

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
        let mut anagrams = phrase.get_anagrams(&dictionary, 42);
        anagrams.sort();
        assert_eq!(expected, anagrams);
    }

    #[test]
    fn it_finds_anagrams_using_all_letters() {
        let phrase = Phrase::new("abc");
        let dictionary: HashSet<&'static str> = ["ab", "c", "zz", "abcd"].into_iter().collect();
        assert_eq!(vec![vec!["ab", "c"]], phrase.get_anagrams(&dictionary, 42));
    }

    #[test]
    fn it_does_not_return_duplicate_anagrams() {
        let phrase = Phrase::new("aaaa");
        let dictionary: HashSet<&'static str> = ["aa", "a"].into_iter().collect();
        let anagrams = phrase.get_anagrams(&dictionary, 42);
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
        assert_eq!(phrase.get_anagrams(&first, 42), phrase.get_anagrams(&reversed, 42));
    }

    #[test]
    fn it_limits_the_number_of_anagrams() {
        let phrase = Phrase::new("aaabbb");
        let dictionary: HashSet<&'static str> =
            ["a", "b", "ab", "ba", "aa", "bb", "aaa", "bbb"]
                .into_iter()
                .collect();
        let anagrams = phrase.get_anagrams(&dictionary, 42);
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
        assert!(Phrase::new("").get_anagrams(&dictionary, 42).is_empty());
    }

    #[test]
    fn it_returns_no_anagrams_for_an_empty_dictionary() {
        let dictionary: HashSet<&'static str> = HashSet::new();
        assert!(Phrase::new("test").get_anagrams(&dictionary, 42).is_empty());
    }

    #[test]
    fn it_ignores_words_that_cannot_be_part_of_the_phrase() {
        let phrase = Phrase::new("test");
        let dictionary: HashSet<&'static str> =
            ["test", "testing", "tesss", "tea"].into_iter().collect();
        assert_eq!(vec![vec!["test"]], phrase.get_anagrams(&dictionary, 42));
    }

    #[test]
    fn it_finds_no_anagram_when_letters_cannot_be_completed() {
        let phrase = Phrase::new("abc");
        let dictionary: HashSet<&'static str> = ["ab", "bc"].into_iter().collect();
        assert!(phrase.get_anagrams(&dictionary, 42).is_empty());
    }

    #[test]
    fn it_can_use_the_same_word_more_than_once() {
        let phrase = Phrase::new("abab");
        let dictionary: HashSet<&'static str> = ["ab"].into_iter().collect();
        assert_eq!(vec![vec!["ab", "ab"]], phrase.get_anagrams(&dictionary, 42));
    }

    #[test]
    fn it_never_returns_more_than_the_limit_or_duplicates() {
        let phrase = Phrase::new("aaaabbbb");
        let dictionary: HashSet<&'static str> =
            ["a", "b", "aa", "bb", "ab", "aabb", "aaab", "bbba"]
                .into_iter()
                .collect();
        let anagrams = phrase.get_anagrams(&dictionary, 42);
        assert!(anagrams.len() <= MAX_ANAGRAMS);
        let unique: HashSet<&Vec<&str>> = anagrams.iter().collect();
        assert_eq!(unique.len(), anagrams.len());
    }

    #[test]
    fn it_shuffles_with_the_seed() {
        let original: Vec<u32> = (0..64).collect();
        let mut same_a = original.clone();
        let mut same_b = original.clone();
        let mut other = original.clone();
        Rng::new(1).shuffle(&mut same_a);
        Rng::new(1).shuffle(&mut same_b);
        Rng::new(2).shuffle(&mut other);

        assert_eq!(same_a, same_b);
        assert_ne!(same_a, other);

        let mut sorted = same_a.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, original);
    }

    #[test]
    fn it_returns_shorter_anagrams_first() {
        let phrase = Phrase::new("abc");
        let dictionary: HashSet<&'static str> =
            ["abc", "a", "b", "c", "ab", "bc", "ac"]
                .into_iter()
                .collect();
        let anagrams = phrase.get_anagrams(&dictionary, 7);
        assert_eq!(vec!["abc"], anagrams[0]);
        let lengths: Vec<usize> = anagrams.iter().map(Vec::len).collect();
        let mut sorted = lengths.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, lengths);
    }

    /// Exhaustive reference implementation used to cross-check the search.
    fn all_anagrams<'a>(phrase: &str, dictionary: &HashSet<&'a str>) -> HashSet<Vec<&'a str>> {
        fn walk<'a>(
            words: &[&'a str],
            remaining: &mut LetterCounts,
            start: usize,
            current: &mut Vec<&'a str>,
            found: &mut HashSet<Vec<&'a str>>,
        ) {
            if remaining.is_empty() {
                let mut anagram = current.clone();
                anagram.sort_unstable();
                found.insert(anagram);
                return;
            }
            for (index, &word) in words.iter().enumerate().skip(start) {
                let counts = LetterCounts::from_str(word);
                if remaining.contains(&counts) {
                    remaining.subtract(&counts);
                    current.push(word);
                    walk(words, remaining, index, current, found);
                    current.pop();
                    remaining.add(&counts);
                }
            }
        }

        let mut words: Vec<&'a str> = dictionary.iter().copied().collect();
        words.sort_unstable();
        let mut remaining = LetterCounts::from_str(phrase);
        let mut found = HashSet::new();
        walk(&words, &mut remaining, 0, &mut Vec::new(), &mut found);
        found
    }

    #[test]
    fn it_matches_an_exhaustive_search_on_small_dictionaries() {
        let cases: [(&str, &[&str]); 3] = [
            ("abc", &["a", "b", "c", "ab", "bc", "ac", "abc"]),
            ("aabb", &["a", "b", "aa", "bb", "ab", "aab", "abb"]),
            ("abcd", &["ab", "cd", "abc", "d", "a", "bcd", "abcd"]),
        ];

        for (phrase_text, words) in cases {
            let phrase = Phrase::new(phrase_text);
            let dictionary: HashSet<&str> = words.iter().copied().collect();
            let expected = all_anagrams(phrase_text, &dictionary);
            let actual_list = phrase.get_anagrams(&dictionary, 42);
            let actual: HashSet<Vec<&str>> = actual_list.iter().cloned().collect();

            assert!(actual.is_subset(&expected), "returned invalid anagrams");
            if expected.len() <= MAX_ANAGRAMS {
                assert_eq!(expected, actual, "missed anagrams for {dictionary:?}");
            }

            let lengths: Vec<usize> = actual_list.iter().map(Vec::len).collect();
            let mut sorted = lengths.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, lengths);
        }
    }

    #[test]
    fn it_always_returns_every_two_word_anagram_first() {
        let dictionary: HashSet<&str> =
            include_str!("../assets/110000_parole_italiane_con_nomi_propri.txt")
                .lines()
                .filter(|word| word.chars().count() > 4)
                .collect();
        let phrase = Phrase::new("angela pesenti gritti");

        for seed in 0..5 {
            let anagrams = phrase.get_anagrams(&dictionary, seed);

            let has_two_word = anagrams.iter().any(|anagram| {
                let mut words = anagram.clone();
                words.sort_unstable();
                words == vec!["serpeggianti", "talenti"]
            });
            assert!(has_two_word, "seed {seed} is missing serpeggianti/talenti");

            if let Some(first_longer) = anagrams.iter().position(|anagram| anagram.len() > 2) {
                assert!(
                    anagrams[first_longer..].iter().all(|anagram| anagram.len() > 2),
                    "seed {seed} returns a longer anagram before shorter ones"
                );
            }
        }
    }
}
