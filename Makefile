# BlazeGrep Makefile
# 便利なコマンドをまとめたMakefile

.PHONY: build release test bench clean run help compare format lint

# デフォルトターゲット
help:
	@echo "BlazeGrep - 利用可能なコマンド:"
	@echo ""
	@echo "  make build      - デバッグビルド"
	@echo "  make release    - リリースビルド（最適化）"
	@echo "  make test       - テスト実行"
	@echo "  make bench      - ベンチマーク実行"
	@echo "  make compare    - 他ツールとの性能比較"
	@echo "  make run        - サンプルデータで実行"
	@echo "  make format     - コードフォーマット"
	@echo "  make lint       - Lintチェック"
	@echo "  make clean      - ビルド成果物を削除"

# ビルド
build:
	cargo build

release:
	cargo build --release
	@echo ""
	@echo "✨ ビルド完了！"
	@echo "実行: ./target/release/blazegrep <pattern> <path>"

# テストとベンチマーク
test:
	cargo test

bench:
	cargo bench
	@echo ""
	@echo "📊 ベンチマーク結果: target/criterion/report/index.html"

# 比較スクリプト実行
compare: release
	@chmod +x scripts/compare.sh
	@echo "性能比較を実行中..."
	@./scripts/compare.sh

# サンプル実行
run: release
	@echo "=== サンプルデータでテスト ==="
	@echo ""
	@echo "1. TODO検索:"
	./target/release/blazegrep "TODO" examples/
	@echo ""
	@echo "2. メールアドレス検索:"
	./target/release/blazegrep -n "[a-z]+@[a-z]+\.(com|org)" examples/
	@echo ""
	@echo "3. ファイル名のみ表示:"
	./target/release/blazegrep -l "http" examples/

# 開発ツール
format:
	cargo fmt

lint:
	cargo clippy -- -W clippy::all

# クリーンアップ
clean:
	cargo clean
	rm -rf test_data/
	rm -rf bench_test_data/
	rm -f go_grep
	@echo "クリーンアップ完了"

# インストール（システムワイド）
install: release
	@echo "システムにインストール中..."
	cargo install --path .
	@echo "✅ インストール完了！"
	@echo "実行: blazegrep <pattern> <path>"

# 依存関係の更新
update:
	cargo update
	@echo "依存関係を更新しました"

# ドキュメント生成
docs:
	cargo doc --open