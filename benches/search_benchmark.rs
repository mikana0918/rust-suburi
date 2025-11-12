use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use regex::Regex;
use rayon::prelude::*;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

// テスト用のファイル作成
fn setup_test_files(dir: &str, num_files: usize, lines_per_file: usize) -> std::io::Result<()> {
    let path = PathBuf::from(dir);
    if path.exists() {
        fs::remove_dir_all(&path)?;
    }
    fs::create_dir_all(&path)?;

    for i in 0..num_files {
        let file_path = path.join(format!("test_{}.txt", i));
        let mut content = String::new();
        for j in 0..lines_per_file {
            if j % 10 == 0 {
                content.push_str(&format!("MATCH_LINE: This is line {} with pattern\n", j));
            } else {
                content.push_str(&format!("Normal line {} without the special word\n", j));
            }
        }
        fs::write(file_path, content)?;
    }

    Ok(())
}

// 単一スレッド検索
fn sequential_search(pattern: &Regex, files: &[PathBuf]) -> usize {
    let mut count = 0;
    for file in files {
        if let Ok(content) = fs::read_to_string(file) {
            for line in content.lines() {
                if pattern.is_match(line) {
                    count += 1;
                }
            }
        }
    }
    count
}

// 並列検索（rayon使用）
fn parallel_search(pattern: &Regex, files: &[PathBuf]) -> usize {
    files
        .par_iter()
        .map(|file| {
            let mut count = 0;
            if let Ok(content) = fs::read_to_string(file) {
                for line in content.lines() {
                    if pattern.is_match(line) {
                        count += 1;
                    }
                }
            }
            count
        })
        .sum()
}

fn benchmark_search(c: &mut Criterion) {
    // テストデータのセットアップ
    let test_dir = "bench_test_data";
    setup_test_files(test_dir, 100, 1000).expect("Failed to setup test files");

    let files: Vec<PathBuf> = WalkDir::new(test_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.path().to_path_buf())
        .collect();

    let pattern = Regex::new("MATCH_LINE").unwrap();

    let mut group = c.benchmark_group("search_comparison");

    // 単一スレッド vs 並列実行のベンチマーク
    group.bench_function("sequential", |b| {
        b.iter(|| sequential_search(black_box(&pattern), black_box(&files)))
    });

    group.bench_function("parallel", |b| {
        b.iter(|| parallel_search(black_box(&pattern), black_box(&files)))
    });

    // スレッド数を変えてベンチマーク
    for threads in [2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::new("parallel_threads", threads),
            threads,
            |b, &threads| {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .unwrap()
                    .install(|| {
                        b.iter(|| parallel_search(black_box(&pattern), black_box(&files)))
                    });
            },
        );
    }

    group.finish();

    // クリーンアップ
    let _ = fs::remove_dir_all(test_dir);
}

criterion_group!(benches, benchmark_search);
criterion_main!(benches);