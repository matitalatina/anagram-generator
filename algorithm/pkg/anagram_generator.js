/* @ts-self-types="./anagram_generator.d.ts" */
import * as wasm from "./anagram_generator_bg.wasm";
import { __wbg_set_wasm } from "./anagram_generator_bg.js";

__wbg_set_wasm(wasm);
wasm.__wbindgen_start();
export {
    get_anagram, start
} from "./anagram_generator_bg.js";
