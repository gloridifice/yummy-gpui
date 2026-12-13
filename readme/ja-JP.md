# yummy-gpui

<div align="center">

[English](../README.md) | [简体中文](zh-CN.md) | 日本語 | [Français](fr-FR.md)

</div>

GPUI Kit 0.11.0 を使ったデスクトップエディター向けの Rust コンポーネント集です。ドキュメント、コマンド、レイアウトの保存はアプリ側で管理します。

## 導入

同じ親ディレクトリにあるプロジェクトの `Cargo.toml` に追加します。

```toml
[dependencies]
yummy-gpui = { path = "../yummy-gpui" }
```

`yummy_gpui::kit::*` をインポートします。Kit の初期化後に `yummy_gpui::theme::install(cx)` でダークテーマを適用するか、アプリのテーマをそのまま使えます。[ウィンドウの初期化](../examples/support/mod.rs)を参照してください。

## サンプル

Rust 2024 対応のツールチェーンと GPUI Kit のネイティブ依存関係を用意し、ライブラリのルートで実行します。ゲーム素材は不要です。

- `cargo run --locked --example controls` — [カウンター](../examples/controls.rs)：アイコンの動き、増減幅の選択、テーマの切り替え。
- `cargo run --locked --example inspector` — [矩形のプロパティ](../examples/inspector.rs)：幅と高さはドラッグで変更し、角丸はボタンで適用します。
- `cargo run --locked --example workspace` — [アイコンブラウザー](../examples/workspace.rs)：幅を調整できるペイン間で選択状態を共有します。
- `cargo run --locked --example dock_playground` — [タブ付きドック](../examples/dock_playground.rs)：同じレイアウトで外観を切り替え、ドラッグでタブを並べ替えたり分割したりできます。「视图」からペインを再表示できます。レイアウトは自動保存されます。

## 開発

[公開 API](../src/lib.rs) · `cargo test --locked --all-targets --features ui-tests` でヘッドレスの操作テストも実行できます。
