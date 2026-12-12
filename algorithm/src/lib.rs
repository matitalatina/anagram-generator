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
    let anagrams = anagram::Phrase::new(phrase).get_anagrams(&dict_hash);
    serde_wasm_bindgen::to_value(&anagrams).map_err(|err| JsValue::from_str(&err.to_string()))
}
