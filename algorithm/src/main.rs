mod anagram;

use clap::{Arg, Command};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let matches = Command::new("Anagram Generator")
        .author("Mattia Natali")
        .arg(
            Arg::new("anagram")
                .index(1)
                .value_name("ANAGRAM")
                .help("The words you're looking for its anagrams")
                .required(true),
        )
        .arg(
            Arg::new("min_chars_count")
                .short('c')
                .long("min-chars-count")
                .value_name("MIN_CHARS_COUNT")
                .default_value("4")
                .help("Minimum length of the words that compose the anagram"),
        )
        .arg(
            Arg::new("max_words_count")
                .short('w')
                .long("max-words-count")
                .value_name("MAX_WORDS_COUNT")
                .default_value("4")
                .help("Maximum number of words that compose the anagram"),
        )
        .arg(
            Arg::new("dictionary_path")
                .short('d')
                .long("dictionary-path")
                .value_name("DICTIONARY_PATH")
                .default_value("assets/110000_parole_italiane_con_nomi_propri.txt")
                .help("Dictionary path"),
        )
        .get_matches();

    let dictionary_path = matches.get_one::<String>("dictionary_path").unwrap();
    let input = File::open(dictionary_path).unwrap();
    let max_word_count: usize = matches
        .get_one::<String>("max_words_count")
        .unwrap()
        .parse()
        .unwrap();
    let min_chars_count: usize = matches
        .get_one::<String>("min_chars_count")
        .unwrap()
        .parse()
        .unwrap();
    let input_anagram = matches.get_one::<String>("anagram").unwrap();
    let vocabulary: HashSet<String> = BufReader::new(input)
        .lines()
        .map(|l| l.unwrap())
        .filter(|w| w.chars().count() > min_chars_count)
        .collect();
    let voc_ref: HashSet<&str> = vocabulary.iter().map(|v| &v[..]).collect();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or_default();
    for r in anagram::Phrase::new(input_anagram).get_anagrams(&voc_ref, seed) {
        if r.len() <= max_word_count {
            println!("{:?}", r)
        }
    }
}
