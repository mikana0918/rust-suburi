use anyhow::{Context, Result};
use clap::Parser;
use rayon::prelude::*;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use walkdir::WalkDir;

/// BlazeGrep - 超高速並列grep実装
/// ripgrepライクな検索ツール
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 検索パターン（正規表現）
    pattern: String,

    /// 検索対象のパス（デフォルト: カレントディレクトリ）
    #[arg(default_value = ".")]
    path: PathBuf,

    /// ファイル名のみを表示
    #[arg(short = 'l', long)]
    files_with_matches: bool,

    /// 行番号を表示
    #[arg(short = 'n', long)]
    line_number: bool,

    /// 大文字小文字を区別しない
    #[arg(short = 'i', long)]
    ignore_case: bool,

    /// 隠しファイルも検索
    #[arg(short = 'a', long)]
    hidden: bool,

    /// 最大並列スレッド数
    #[arg(short = 'j', long, default_value = "0")]
    threads: usize,

    /// 検索の最大深さ
    #[arg(short = 'd', long)]
    max_depth: Option<usize>,
}

#[derive(Debug)]
struct Match {
    path: PathBuf,
    line_number: usize,
    line_content: String,
}

struct SearchResult {
    matches: Vec<Match>,
}

impl SearchResult {
    fn new() -> Self {
        Self {
            matches: Vec::new(),
        }
    }

    fn add_match(&mut self, m: Match) {
        self.matches.push(m);
    }
}

fn search_file(path: &Path, pattern: &Regex, args: &Args) -> Result<Vec<Match>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("ファイルの読み込みに失敗: {}", path.display()))?;

    let mut matches = Vec::new();

    for (line_number, line) in content.lines().enumerate() {
        if pattern.is_match(line) {
            matches.push(Match {
                path: path.to_path_buf(),
                line_number: line_number + 1,
                line_content: line.to_string(),
            });

            // ファイル名のみ表示モードなら1つ見つかれば終了
            if args.files_with_matches {
                break;
            }
        }
    }

    Ok(matches)
}

fn should_skip_file(entry: &walkdir::DirEntry, hidden: bool) -> bool {
    if !hidden {
        if let Some(file_name) = entry.file_name().to_str() {
            if file_name.starts_with('.') {
                return true;
            }
        }
    }
    
    // バイナリファイルや特定のディレクトリをスキップ
    if entry.path().is_dir() {
        if let Some(name) = entry.file_name().to_str() {
            return matches!(name, "target" | "node_modules" | ".git" | "vendor");
        }
    }
    
    false
}

fn collect_files(path: &Path, args: &Args) -> Vec<PathBuf> {
    let mut walker = WalkDir::new(path);
    
    if let Some(depth) = args.max_depth {
        walker = walker.max_depth(depth);
    }

    walker
        .into_iter()
        .filter_entry(|e| !should_skip_file(e, args.hidden))
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.path().to_path_buf())
        .collect()
}

fn main() -> Result<()> {
    let args = Args::parse();

    // スレッドプール設定
    if args.threads > 0 {
        rayon::ThreadPoolBuilder::new()
            .num_threads(args.threads)
            .build_global()
            .context("スレッドプールの初期化に失敗")?;
    }

    // 正規表現パターンをコンパイル
    let pattern = if args.ignore_case {
        Regex::new(&format!("(?i){}", args.pattern))
    } else {
        Regex::new(&args.pattern)
    }
    .with_context(|| format!("無効な正規表現パターン: {}", args.pattern))?;

    // ファイルを収集
    let files = collect_files(&args.path, &args);
    
    if files.is_empty() {
        eprintln!("検索対象のファイルが見つかりません");
        return Ok(());
    }

    // 並列検索実行
    let results = Arc::new(Mutex::new(SearchResult::new()));
    
    files.par_iter().for_each(|file| {
        if let Ok(matches) = search_file(file, &pattern, &args) {
            if !matches.is_empty() {
                let mut results = results.lock().unwrap();
                for m in matches {
                    results.add_match(m);
                }
            }
        }
    });

    // 結果を表示
    let results = results.lock().unwrap();
    
    if args.files_with_matches {
        // ファイル名のみ表示
        let mut unique_files: Vec<_> = results
            .matches
            .iter()
            .map(|m| m.path.as_path())
            .collect();
        unique_files.sort();
        unique_files.dedup();
        
        for file in unique_files {
            println!("{}", file.display());
        }
    } else {
        // 通常表示
        for m in &results.matches {
            if args.line_number {
                println!("{}:{}:{}", m.path.display(), m.line_number, m.line_content);
            } else {
                println!("{}:{}", m.path.display(), m.line_content);
            }
        }
    }

    let match_count = results.matches.len();
    if match_count > 0 {
        eprintln!("\n{} 件のマッチが見つかりました", match_count);
    } else {
        eprintln!("マッチが見つかりませんでした");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_matching() {
        let pattern = Regex::new("test").unwrap();
        assert!(pattern.is_match("this is a test"));
        assert!(!pattern.is_match("no match here"));
    }
}