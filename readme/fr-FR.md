# yummy-gpui

<div align="center">

[English](../README.md) | [简体中文](zh-CN.md) | [日本語](ja-JP.md) | Français

</div>

Composants Rust pour les éditeurs de bureau fondés sur GPUI Kit 0.11.0. L’application gère les documents, les commandes et la sauvegarde de la disposition des panneaux.

## Prise en main

Ajoutez cette dépendance au `Cargo.toml` d’un projet voisin :

```toml
[dependencies]
yummy-gpui = { path = "../yummy-gpui" }
```

Importez `yummy_gpui::kit::*`. Après l’initialisation de Kit, appelez `yummy_gpui::theme::install(cx)` pour utiliser le thème sombre de l’éditeur ou conservez votre thème. Voir [l’initialisation de la fenêtre](../examples/support/mod.rs).

## Exemples

Exécutez ces commandes à la racine de la bibliothèque avec Rust 2024 et les dépendances natives de GPUI Kit. Aucun fichier du jeu n’est nécessaire.

- `cargo run --locked --example controls` — [compteur](../examples/controls.rs) avec icônes animées, choix du pas et changement de thème.
- `cargo run --locked --example inspector` — [propriétés du rectangle](../examples/inspector.rs) : modifiez les dimensions par glissement et validez le rayon des angles avec un bouton.
- `cargo run --locked --example workspace` — [navigateur d’icônes](../examples/workspace.rs) avec une sélection commune aux panneaux redimensionnables.
- `cargo run --locked --example dock_playground` — [panneaux à onglets](../examples/dock_playground.rs). Comparez les styles à disposition égale, déplacez les onglets pour les réordonner ou scinder un panneau et rouvrez les panneaux via « 视图 ». La disposition est enregistrée automatiquement.

## Développement

[API publique](../src/lib.rs) · `cargo test --locked --all-targets --features ui-tests` inclut les tests d’interaction sans affichage.
