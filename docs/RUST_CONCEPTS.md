# Rust概念ガイド - BlazeGrepで学ぶ

このドキュメントでは、BlazeGrepで使用されている重要なRust概念を解説します。

## 1. ゼロコスト抽象化（Zero-Cost Abstractions）

### 概念
「抽象化を使用しても、手書きコードと同等以上の性能が得られる」というRustの核心原則。

### BlazeGrepでの実装例

```rust
// 高レベルなイテレータAPI
files.par_iter()
    .filter(|file| file.is_file())
    .map(|file| search_file(file, &pattern))
    .flatten()
    .collect()
```

コンパイル後は以下のような低レベルコードと同等の性能：

```rust
// 手書きループ（概念的な等価物）
let mut results = Vec::new();
for file in files {
    if file.is_file() {
        let matches = search_file(file, &pattern);
        for m in matches {
            results.push(m);
        }
    }
}
```

**利点**:
- 読みやすく保守しやすい高レベルコード
- 実行時オーバーヘッドなし
- コンパイラが最適化

## 2. 所有権システム（Ownership System）

### 概念
Rustの独自のメモリ管理システム。ガベージコレクション不要で安全性を保証。

### 所有権の3つのルール

1. 各値は「所有者」変数を持つ
2. 同時に存在できる所有者は1つだけ
3. 所有者がスコープを抜けると値は破棄される

### BlazeGrepでの実装例

```rust
// path は String を所有
fn search_file(path: &Path, pattern: &Regex) -> Result<Vec<Match>> {
    // content は String を所有
    let content = fs::read_to_string(path)?;
    
    // content の所有権を消費せず、参照を使用
    for line in content.lines() {
        // ...
    }
    
    // content はここでドロップされる（自動メモリ解放）
    Ok(matches)
}
```

**利点**:
- メモリリークなし
- ダングリングポインタなし
- データ競合なし（コンパイル時保証）

## 3. 借用（Borrowing）

### 概念
所有権を移動せずにデータへの参照を渡す仕組み。

### 不変借用と可変借用

```rust
// 不変借用（&T）- 複数同時に可能
fn read_data(s: &String) {
    println!("{}", s);
}

// 可変借用（&mut T）- 同時に1つだけ
fn modify_data(s: &mut String) {
    s.push_str(" modified");
}

let mut text = String::from("hello");
read_data(&text);        // OK
read_data(&text);        // OK: 複数の不変借用
modify_data(&mut text);  // OK: 可変借用
```

### BlazeGrepでの使用例

```rust
// pattern は不変借用で複数のスレッドから安全に使用
files.par_iter().for_each(|file| {
    search_file(file, &pattern, &args)  // &pattern は不変借用
});
```

## 4. 並列処理（Rayon）

### 概念
データ並列性を簡単かつ安全に実現するライブラリ。

### 順次処理 vs 並列処理

```rust
// 順次処理
let results: Vec<_> = files.iter()
    .map(|f| search_file(f))
    .collect();

// 並列処理（Rayon）
let results: Vec<_> = files.par_iter()  // .iter() を .par_iter() に変更するだけ
    .map(|f| search_file(f))
    .collect();
```

### BlazeGrepでの並列化戦略

```rust
// ファイルレベルで並列化
files.par_iter().for_each(|file| {
    // 各ファイルは異なるスレッドで処理
    let matches = search_file(file, pattern);
    
    // 結果の集約は排他制御
    let mut results = results.lock().unwrap();
    results.extend(matches);
});
```

**特徴**:
- ワークスティーリング（負荷分散）
- データ競合の自動検出（コンパイル時）
- CPU数に応じた自動スケーリング

## 5. Arc と Mutex

### Arc（Atomic Reference Counted）

スレッド間で安全にデータを共有するための参照カウント。

```rust
let results = Arc::new(Mutex::new(Vec::new()));

// Arc をcloneして各スレッドに渡す
let results_clone = Arc::clone(&results);
thread::spawn(move || {
    // results_clone を使用
});
```

### Mutex（Mutual Exclusion）

排他制御でデータの安全な変更を保証。

```rust
let results = Arc::new(Mutex::new(SearchResult::new()));

files.par_iter().for_each(|file| {
    let matches = search_file(file);
    
    // ロックを取得してデータを変更
    let mut results = results.lock().unwrap();
    results.add_matches(matches);
    // ロックはここで自動解放
});
```

## 6. エラーハンドリング（Result型）

### Result<T, E>

Rustのエラーハンドリングは `Result` 型で表現。

```rust
fn search_file(path: &Path) -> Result<Vec<Match>, std::io::Error> {
    // ? 演算子でエラー伝播
    let content = fs::read_to_string(path)?;
    
    // 成功時は Ok で包む
    Ok(matches)
}
```

### anyhowクレート

エラーハンドリングを簡潔に：

```rust
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let content = fs::read_to_string(path)
        .context("ファイルの読み込みに失敗")?;
    
    // エラー時、contextで追加情報を提供
    Ok(())
}
```

## 7. パターンマッチング

### 強力なパターンマッチ

```rust
match fs::read_to_string(path) {
    Ok(content) => {
        // 成功時の処理
    }
    Err(e) => {
        // エラー時の処理
        eprintln!("Error: {}", e);
    }
}

// if let による簡潔な記述
if let Ok(content) = fs::read_to_string(path) {
    // 成功時のみ実行
}
```

## 8. トレイト（Trait）

### インターフェースの定義

```rust
// Iterator トレイト
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// Rayon の ParallelIterator
use rayon::prelude::*;

files.par_iter()  // ParallelIterator を実装
    .map(|f| search_file(f))
    .collect()
```

## 9. ライフタイム（Lifetime）

### 参照の有効期間を保証

```rust
// 'a はライフタイムパラメータ
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

BlazeGrepでは、多くの場合ライフタイムはコンパイラが推論。

## 10. クロージャ

### 関数的プログラミング

```rust
// クロージャの使用
files.par_iter()
    .filter(|file| file.is_file())  // クロージャ
    .map(|file| {                   // クロージャ
        search_file(file, &pattern)
    })
    .collect()
```

## パフォーマンス最適化のポイント

### 1. イテレータの活用

```rust
// 悪い例：中間コレクションを作成
let files: Vec<_> = walker.collect();
let results: Vec<_> = files.iter().map(search).collect();

// 良い例：遅延評価
let results: Vec<_> = walker
    .map(search)
    .collect();  // 1回だけアロケーション
```

### 2. 参照の活用

```rust
// 悪い例：所有権の移動
fn process(data: String) { }

// 良い例：参照を使用
fn process(data: &str) { }
```

### 3. 並列化の粒度

```rust
// ファイル単位で並列化（適切）
files.par_iter().for_each(|file| {
    search_file(file)
});

// 行単位で並列化（オーバーヘッド大）- 避けるべき
lines.par_iter().for_each(|line| {
    search_line(line)
});
```

## まとめ

BlazeGrepは以下のRust概念を実践：

1. **ゼロコスト抽象化**: 高レベルAPI + 低レベル性能
2. **所有権**: 安全なメモリ管理
3. **借用**: 効率的なデータ共有
4. **Rayon**: 簡単な並列化
5. **Arc/Mutex**: スレッド安全なデータ共有
6. **Result**: 明示的エラーハンドリング

これらの組み合わせで、安全で高速なCLIツールを実現しています。