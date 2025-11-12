#!/bin/bash
# BlazeGrepと他のツールの性能比較スクリプト

set -e

echo "=== BlazeGrep パフォーマンス比較 ==="
echo ""

# テストデータの生成
TEST_DIR="test_data"
if [ ! -d "$TEST_DIR" ]; then
    echo "テストデータを生成中..."
    mkdir -p "$TEST_DIR"
    for i in {1..100}; do
        for j in {1..1000}; do
            if [ $((j % 10)) -eq 0 ]; then
                echo "MATCH_LINE: This is line $j with the pattern to find" >> "$TEST_DIR/file_$i.txt"
            else
                echo "Normal line $j without any special content here" >> "$TEST_DIR/file_$i.txt"
            fi
        done
    done
    echo "テストデータ生成完了: 100ファイル × 1000行"
    echo ""
fi

PATTERN="MATCH_LINE"

echo "検索パターン: $PATTERN"
echo "対象: $TEST_DIR (100ファイル、100,000行)"
echo ""

# BlazeGrep
if [ -f "./target/release/blazegrep" ]; then
    echo "--- BlazeGrep (並列) ---"
    time ./target/release/blazegrep -l "$PATTERN" "$TEST_DIR" > /dev/null
    echo ""
else
    echo "BlazeGrepがビルドされていません。cargo build --releaseを実行してください。"
    echo ""
fi

# GNU grep
if command -v grep &> /dev/null; then
    echo "--- GNU grep ---"
    time grep -r "$PATTERN" "$TEST_DIR" > /dev/null
    echo ""
fi

# ripgrep (rg)
if command -v rg &> /dev/null; then
    echo "--- ripgrep ---"
    time rg "$PATTERN" "$TEST_DIR" > /dev/null
    echo ""
fi

# The Silver Searcher (ag)
if command -v ag &> /dev/null; then
    echo "--- ag (Silver Searcher) ---"
    time ag "$PATTERN" "$TEST_DIR" > /dev/null
    echo ""
fi

# Node.js実装（存在する場合）
if [ -f "./scripts/node_grep.js" ]; then
    echo "--- Node.js実装 ---"
    time node ./scripts/node_grep.js "$PATTERN" "$TEST_DIR" > /dev/null
    echo ""
fi

echo "=== メモリ使用量の比較 ==="
echo ""

# BlazeGrep
if [ -f "./target/release/blazegrep" ]; then
    echo "--- BlazeGrep ---"
    /usr/bin/time -v ./target/release/blazegrep -l "$PATTERN" "$TEST_DIR" 2>&1 | grep "Maximum resident"
    echo ""
fi

echo "比較完了！"
echo ""
echo "ヒント: より詳細なベンチマークには 'cargo bench' を使用してください"