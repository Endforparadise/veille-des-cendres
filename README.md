# Veille des Cendres

Metroidvania 2D médiéval en Rust (macroquad), compilé en WebAssembly.

- 5 classes : Chevalier, Archère, Assassin, Mage, Berserker
- 9 salles, 3 boss, dons (Élan, Griffes, Cape du vent), énigmes, feux de camp

## Compiler

```
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/veille.wasm web/
```

Puis servir le dossier `web/` (ex. `python3 -m http.server` dans `web/`).

`version-js/` contient le premier prototype en JavaScript.
