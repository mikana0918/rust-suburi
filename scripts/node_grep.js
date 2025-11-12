#!/usr/bin/env node
// Node.js版grep実装（比較用）

const fs = require('fs');
const path = require('path');

function walkDir(dir, callback) {
    const files = fs.readdirSync(dir);
    
    files.forEach(file => {
        const filePath = path.join(dir, file);
        const stat = fs.statSync(filePath);
        
        if (stat.isDirectory()) {
            // スキップするディレクトリ
            if (file === 'node_modules' || file === '.git' || file === 'target') {
                return;
            }
            walkDir(filePath, callback);
        } else {
            callback(filePath);
        }
    });
}

function searchFile(filePath, pattern) {
    try {
        const content = fs.readFileSync(filePath, 'utf8');
        const lines = content.split('\n');
        const matches = [];
        
        lines.forEach((line, index) => {
            if (pattern.test(line)) {
                matches.push({
                    file: filePath,
                    line: index + 1,
                    content: line
                });
            }
        });
        
        return matches;
    } catch (err) {
        // バイナリファイルなどはスキップ
        return [];
    }
}

function main() {
    const args = process.argv.slice(2);
    
    if (args.length < 2) {
        console.error('Usage: node node_grep.js <pattern> <directory>');
        process.exit(1);
    }
    
    const pattern = new RegExp(args[0]);
    const searchDir = args[1];
    
    const allMatches = [];
    
    walkDir(searchDir, (filePath) => {
        const matches = searchFile(filePath, pattern);
        allMatches.push(...matches);
    });
    
    // 結果を出力
    allMatches.forEach(match => {
        console.log(`${match.file}:${match.line}:${match.content}`);
    });
    
    console.error(`\n${allMatches.length} matches found`);
}

main();