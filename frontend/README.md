# Anagram Generator - Frontend

React + TypeScript frontend for the anagram generator. The anagram algorithm is
compiled to WebAssembly from the Rust code in [`../algorithm`](../algorithm).

## Development

```sh
npm install
npm run start     # webpack dev server
npm run build     # production bundle in dist/
npm run typecheck # TypeScript type checking
```

The `anagram` dependency is linked to the wasm package in
`../algorithm/pkg`. Rebuild it with `wasm-pack build` (inside `algorithm/`)
after changing the Rust code.
