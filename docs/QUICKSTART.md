# クイックスタートガイド

BlazeGrepを5分で使い始めるためのガイド

## 前提条件

Rust開発環境が必要です：

```bash
# Rustをインストール（未インストールの場合）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

## インストール

```bash
# リポジトリをクローン
git clone <your-repo-url>
cd blazegrep

# リリースビルド（最適化あり）
cargo build --release

# 実行ファイルへのパスを確認
ls -lh target/release/blazegrep
```

## 基本的な使い方

### 1. シンプルな検索

```bash
# サンプルデータで試す
./target/release/blazegrep "TODO" examples/

# 出力例：
# examples/sample_data.txt:TODO: Add more features to the search tool
# 
# 1 件のマッチが見つかりました
```

### 2. 行番号付きで検索

```bash
./target/release/blazegrep -n "email" examples/
# 出力例：
# examples/sample_data.txt:7:Email addresses:
```

### 3. ファイル名のみ表示

```bash
./target/release/blazegrep -l "http" examples/
# 出力例：
# examples/sample_data.txt
```

### 4. 正規表現を使った検索

```bash
# メールアドレスを検索
./target/release/blazegrep "[a-z]+@[a-z]+\.(com|org)" examples/

# 数字のみの行を検索
./target/release/blazegrep "^[0-9]+$" examples/

# URLを検索
./target/release/blazegrep "https?://[^\s]+" examples/
```

### 5. 大文字小文字を区別せずに検索

```bash
./target/release/blazegrep -i "todo" examples/
# TODOもtodoもマッチ
```

## パフォーマンステスト

### ベンチマークの実行

```bash
# Criterionベンチマークを実行
cargo bench

# 結果は target/criterion/report/index.html に生成されます
# ブラウザで開く：
firefox target/criterion/report/index.html
```

### 他のツールとの比較

```bash
# 比較スクリプトを実行可能にする
chmod +x scripts/compare.sh

# 比較を実行（テストデータを自動生成）
./scripts/compare.sh
```

比較結果例：
```
=== BlazeGrep パフォーマンス比較 ===

検索パターン: MATCH_LINE
対象: test_data (100ファイル、100,000行)

--- BlazeGrep (並列) ---
real    0m0.089s
user    0m0.312s
sys     0m0.024s

--- GNU grep ---
real    0m0.456s
user    0m0.432s
sys     0m0.020s

--- ripgrep ---
real    0m0.095s
user    0m0.340s
sys     0m0.028s
```

## 開発者向け

### テストの実行

```bash
# 単体テストを実行
cargo test

# 詳細な出力で実行
cargo test -- --nocapture
```

### デバッグビルド

```bash
# デバッグビルド（高速コンパイル、遅い実行）
cargo build

# 実行
./target/debug/blazegrep pattern path/
```

### コードのフォーマット

```bash
# コードを自動フォーマット
cargo fmt

# フォーマットチェック
cargo fmt -- --check
```

### Lintチェック

```bash
# Clippyで静的解析
cargo clippy

# より厳密なチェック
cargo clippy -- -W clippy::all
```

## トラブルシューティング

### 問題: cargo: command not found

```bash
# Rustを再インストール
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 問題: コンパイルが遅い

```bash
# 並列ビルドのジョブ数を制限
cargo build --release -j 2
```

### 問題: メモリ不足エラー

```bash
# リンカーを変更（Linuxの場合）
sudo apt-get install lld
export RUSTFLAGS="-C link-arg=-fuse-ld=lld"
cargo build --release
```

## 次のステップ

1. [README.md](../README.md) - 完全な機能とオプション
2. [RUST_CONCEPTS.md](./RUST_CONCEPTS.md) - Rust概念の詳細解説
3. コードを読む - [`src/main.rs`](../src/main.rs)

## 便利なエイリアス

`.bashrc` や `.zshrc` に追加：

```bash
# BlazeGrepのエイリアス
alias bg='./target/release/blazegrep'
alias bgn='./target/release/blazegrep -n'
alias bgl='./target/release/blazegrep -l'
alias bgi='./target/release/blazegrep -i'
```

使用例：
```bash
bg "pattern" .
bgn "error" src/
bgl "TODO" .
```

## パフォーマンスチューニング

### スレッド数の調整

```bash
# スレッド数を指定（CPUコア数以下を推奨）
./target/release/blazegrep -j 4 pattern path/

# 自動（デフォルト、推奨）
./target/release/blazegrep pattern path/
```

### 検索深さの制限

```bash
# 最大3階層まで検索
./target/release/blazegrep -d 3 pattern path/
```

楽しい検索を！🔥