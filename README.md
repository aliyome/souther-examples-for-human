---
type: Reference
description: souther examples の JSON 出力を人間向けおよび省トークン形式で表示する Rust 製 CLI souther-ex の利用ガイド。
tags: [souther, cli, rust]
generated:
  by: "antigravity/gemini-neon-medium"
  at: "2026-12-24T05:51:00Z"
sources:
  - id: cli-src
    resource: /src/cli.rs
    title: souther-ex CLI オプション定義
  - id: mise-config
    resource: /mise.toml
    title: mise ツール・タスク定義
---

# souther-ex

`souther examples --format json` の出力を、人間が読みやすい診断レイアウト（デフォルト）と AI エージェント・CI 向けの省トークン形式（`--compact`）で描画する Rust 製 CLI です。[^cli-src]

## セットアップ

[mise.toml](mise.toml) で Java、Rust、`souther` を管理しています。[^mise-config]

```bash
mise install
mise run install
```

## 使い方

### ラッパー実行（推奨）

引数を渡すと内部で `souther examples --format json <args...>` を実行します。`--strict` の終了コードや `--generate`・コンパイルエラーの標準エラー出力はそのまま透過します。[^cli-src]

```bash
# 人間向け出力（デフォルト）
souther-ex trip.sou

# 省トークン出力
souther-ex --compact trip.sou

# souther examples のオプションはそのまま渡せる
souther-ex --strict --behavior submit trip.sou
souther-ex --generate trip.sou
```

### パイプ入力

引数なしで標準入力から JSON を受け取ることもできます。[^cli-src]

```bash
souther examples --format json trip.sou | souther-ex
souther examples --format json trip.sou | souther-ex --compact
```

### オプション

| オプション | 説明 |
| --- | --- |
| `--compact` | 1 ギャップ 1 行のプレーンテキスト出力（ANSI・罫線なし）[^cli-src] |
| `--color <auto\|always\|never>` | ANSI カラー制御（デフォルト `auto`、`NO_COLOR` を尊重）[^cli-src] |
| `-h`, `--help` | ヘルプを表示[^cli-src] |
| `-V`, `--version` | バージョンを表示[^cli-src] |

`--format` は `souther-ex` が内部で指定するため使用できません。出力切替には `--compact` を使います。[^cli-src]

## 開発タスク

[mise.toml](mise.toml) に定義したタスクでビルド・検証・デモ実行を行えます。[^mise-config]

```bash
mise run build         # ビルド
mise run test          # テスト実行
mise run lint          # clippy 実行
mise run demo          # フィクスチャで人間向け出力を確認
mise run demo-compact  # フィクスチャで compact 出力を確認
mise run install       # ローカルインストール
```

[^cli-src]: `src/cli.rs` の引数パース定義とヘルプテキスト。
[^mise-config]: `mise.toml` の `[tools]` および `[tasks.*]` 定義。
