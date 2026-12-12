mod anagram;

use std::collections::HashSet;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn get_anagram(phrase: &str, dictionary: &JsValue) -> Result<JsValue, JsValue> {
    let dict: Vec<String> = serde_wasm_bindgen::from_value(dictionary.clone())
        .map_err(|err| JsValue::from_str(&err.to_string()))?;
    let dict_hash: HashSet<&str> = dict.iter().map(|w| w.as_str()).collect();
    let seed = (js_sys::Math::random() * u64::MAX as f64) as u64;
    let anagrams = anagram::Phrase::new(phrase).get_anagrams(&dict_hash, seed);
    serde_wasm_bindgen::to_value(&anagrams).map_err(|err| JsValue::from_str(&err.to_string()))
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn it_gets_anagrams_from_js_values() {
        let dictionary =
            serde_wasm_bindgen::to_value(&vec!["matita", "latina", "ama", "latitanti", "borsa"])
                .unwrap();
        let anagrams = get_anagram("Mattia Natali", &dictionary).unwrap();
        let parsed: Vec<Vec<String>> = serde_wasm_bindgen::from_value(anagrams).unwrap();
        assert_eq!(2, parsed.len());
        assert!(parsed.contains(&vec!["ama".to_string(), "latitanti".to_string()]));
        assert!(parsed.contains(&vec!["latina".to_string(), "matita".to_string()]));
    }

    #[wasm_bindgen_test]
    fn it_returns_an_error_for_an_invalid_dictionary() {
        let invalid = JsValue::from_str("not a dictionary");
        assert!(get_anagram("test", &invalid).is_err());
    }
}
