package main

// Go版grep実装（比較用）
// ビルド: go build -o go_grep scripts/go_grep.go
// 実行: ./go_grep <pattern> <directory>

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"sync"
)

type Match struct {
	File    string
	Line    int
	Content string
}

func searchFile(path string, pattern *regexp.Regexp, wg *sync.WaitGroup, results chan<- Match) {
	defer wg.Done()

	file, err := os.Open(path)
	if err != nil {
		return
	}
	defer file.Close()

	scanner := bufio.NewScanner(file)
	lineNum := 0

	for scanner.Scan() {
		lineNum++
		line := scanner.Text()
		if pattern.MatchString(line) {
			results <- Match{
				File:    path,
				Line:    lineNum,
				Content: line,
			}
		}
	}
}

func walkDirectory(dir string, pattern *regexp.Regexp) ([]Match, error) {
	var wg sync.WaitGroup
	results := make(chan Match, 1000)
	matches := []Match{}

	// 結果を収集するgoroutine
	done := make(chan bool)
	go func() {
		for match := range results {
			matches = append(matches, match)
		}
		done <- true
	}()

	// ファイルをウォーク
	err := filepath.Walk(dir, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return nil
		}

		if info.IsDir() {
			// スキップするディレクトリ
			name := info.Name()
			if name == "node_modules" || name == ".git" || name == "target" || name == "vendor" {
				return filepath.SkipDir
			}
			return nil
		}

		wg.Add(1)
		go searchFile(path, pattern, &wg, results)
		return nil
	})

	wg.Wait()
	close(results)
	<-done

	return matches, err
}

func main() {
	if len(os.Args) < 3 {
		fmt.Fprintf(os.Stderr, "Usage: %s <pattern> <directory>\n", os.Args[0])
		os.Exit(1)
	}

	patternStr := os.Args[1]
	searchDir := os.Args[2]

	pattern, err := regexp.Compile(patternStr)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Invalid regex pattern: %v\n", err)
		os.Exit(1)
	}

	matches, err := walkDirectory(searchDir, pattern)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error walking directory: %v\n", err)
		os.Exit(1)
	}

	// 結果を出力
	for _, match := range matches {
		fmt.Printf("%s:%d:%s\n", match.File, match.Line, match.Content)
	}

	fmt.Fprintf(os.Stderr, "\n%d matches found\n", len(matches))
}