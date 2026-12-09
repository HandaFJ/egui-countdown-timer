# egui Countdown Timer(カウントダウンタイマー)

<img width="472" height="644" alt="app" src="https://github.com/user-attachments/assets/a8f7397d-f065-4532-8937-d57f57bcea6d" />

Rust と egui で作った、スライダー操作と円グラフ表示に対応したカウントダウンタイマーです。残り時間に応じて円グラフが削れていき、終了時に画面内の通知バナーと背景点滅でお知らせします。

## 主な機能

- **スライダーで時間設定:** 5秒〜120秒（1秒刻み）の範囲でタイマー時間を調整できます。
- **円グラフの減少表示:** 残り時間の割合に応じて扇形が削れ、残り25%以下になると色が変わります。
- **スタート / 一時停止 / リセット:** カウントダウンの制御と再設定ができます。
- **タイマー終了通知:** 終了時に赤い通知バナーと背景フラッシュを表示します（`閉じる`・再スタート・リセット・スライダー操作で解除）。
- **日本語フォント対応:** `assets/fonts/NotoSansJP-Regular.ttf` をバイナリに埋め込んで日本語を描画します。

## ディレクトリ構成

```text
.
├── Cargo.toml
├── .gitignore
├── README.md
├── assets/
│   └── fonts/
│       └── NotoSansJP-Regular.ttf
└── src/
    └── main.rs
```

※フォントについて
リポジトリにフォントが含まれていない場合は、Google Fonts (Noto Sans JP) 等から .ttf ファイルを取得し、assets/fonts/NotoSansJP-Regular.ttf に配置してください。

## 事前準備と実行方法

1. assets/fonts/NotoSansJP-Regular.ttf を配置します。(フォントがない場合)
2. プロジェクトルートで以下のコマンドを実行してビルド・起動します。

```Bash
cargo run
```

## 依存関係

```
eframe = "0.29"
egui = "0.29"
```
