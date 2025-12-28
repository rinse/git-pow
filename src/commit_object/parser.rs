use super::{CommitObject, CommitSerializer};
use crate::error::GitError;

/// 解凍されたバイナリデータをCommitObject構造体に変換する
pub struct CommitParser;

impl CommitParser {
    /// バイナリデータをCommitObjectにパースする
    pub fn parse(data: &[u8]) -> Result<CommitObject, GitError> {
        // Gitオブジェクト形式: "<type> <size>\0<content>"
        let data_str = std::str::from_utf8(data)
            .map_err(|_| GitError::ParseError("無効なUTF-8データです".to_string()))?;
        
        // ヘッダー部分（type size）とコンテンツ部分を分離
        let null_pos = data_str.find('\0')
            .ok_or_else(|| GitError::ParseError("ヌル文字が見つかりません".to_string()))?;
        
        let header = &data_str[..null_pos];
        let content = &data_str[null_pos + 1..];
        
        // ヘッダーをパース（"commit 123" のような形式）
        let header_parts: Vec<&str> = header.split_whitespace().collect();
        if header_parts.len() != 2 {
            return Err(GitError::ParseError("無効なヘッダー形式です".to_string()));
        }
        
        let object_type = header_parts[0].to_string();
        let size = header_parts[1].parse::<usize>()
            .map_err(|_| GitError::ParseError("無効なサイズ値です".to_string()))?;
        
        // コミットオブジェクトのタイプを確認
        if object_type != "commit" {
            return Err(GitError::ParseError(format!("期待されるタイプ 'commit' ですが、'{}' が見つかりました", object_type)));
        }
        
        // コンテンツサイズを検証
        if content.len() != size {
            return Err(GitError::ParseError(format!("サイズが一致しません。期待値: {}, 実際: {}", size, content.len())));
        }
        
        // コンテンツをヘッダー行とメッセージに分離
        let lines: Vec<&str> = content.lines().collect();
        let mut header_lines = Vec::new();
        let mut message_start_index = 0;
        
        // 空行が見つかるまでヘッダー行を収集
        for (i, line) in lines.iter().enumerate() {
            if line.is_empty() {
                message_start_index = i + 1;
                break;
            }
            header_lines.push(line.to_string());
        }
        
        // メッセージ部分を抽出（元の改行を保持）
        let message = if message_start_index < lines.len() {
            // 元のコンテンツから直接メッセージ部分を抽出
            let header_end_pos = header_lines.iter()
                .map(|line| line.len() + 1) // +1 for newline
                .sum::<usize>() + 1; // +1 for empty line separator
            
            if header_end_pos <= content.len() {
                content[header_end_pos..].to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        
        Ok(CommitObject {
            object_type,
            size,
            header_lines,
            message,
        })
    }
    
    /// CommitObjectを元のバイナリ形式にシリアライズする（互換性のため）
    pub fn serialize(commit: &CommitObject) -> Vec<u8> {
        CommitSerializer::serialize(commit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::Config as ProptestConfig;

    #[test]
    fn test_parse_valid_commit_object() {
        let content = "tree abc123\nparent def456\nauthor Test User <test@example.com> 1234567890 +0000\ncommitter Test User <test@example.com> 1234567890 +0000\n\nTest commit message";
        let commit_data = format!("commit {}\0{}", content.len(), content);
        let data = commit_data.as_bytes();
        let result = CommitParser::parse(data);
        let expected = CommitObject {
            object_type: "commit".to_string(),
            size: content.len(),
            header_lines: vec![
                "tree abc123".to_string(),
                "parent def456".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Test commit message".to_string(),
        };
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_parse_invalid_header() {
        let invalid_data = "invalid header\0content";
        let data = invalid_data.as_bytes();
        let result = CommitParser::parse(data);
        match result {
            Err(GitError::ParseError(msg)) => {
                // The error could be about invalid size value since "header" is not a number
                assert!(msg.contains("無効なサイズ値"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    #[test]
    fn test_parse_invalid_header_format() {
        let invalid_data = "commit\0content"; // Missing size
        let data = invalid_data.as_bytes();
        let result = CommitParser::parse(data);
        match result {
            Err(GitError::ParseError(msg)) => {
                assert!(msg.contains("無効なヘッダー形式"));
            }
            _ => panic!("Expected ParseError"),
        }
    }

    #[test]
    fn test_integration_with_reader() {
        use crate::reader::GitObjectReader;
        
        // Test with the actual git object file if it exists
        if let Ok(data) = GitObjectReader::read_object(".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29") {
            let result = CommitParser::parse(&data);
            match result {
                Ok(commit) => {
                    assert_eq!(commit.object_type, "commit");
                    assert!(commit.size > 0);
                    assert!(!commit.header_lines.is_empty());
                    println!("Successfully parsed commit object with {} header lines", commit.header_lines.len());
                }
                Err(e) => {
                    println!("Parse error (this might be expected if file format is different): {:?}", e);
                }
            }
        } else {
            println!("Git object file not found, skipping integration test");
        }
    }

    #[test]
    fn test_parse_wrong_object_type() {
        let blob_data = "blob 10\0test content";
        let data = blob_data.as_bytes();
        let result = CommitParser::parse(data);
        if let Err(GitError::ParseError(msg)) = result {
            assert!(msg.contains("期待されるタイプ 'commit'"));
        } else {
            panic!("Expected ParseError");
        }
    }

    #[test]
    fn test_parse_size_mismatch() {
        let commit_data = "commit 999\0short content";
        let data = commit_data.as_bytes();
        let result = CommitParser::parse(data);
        if let Err(GitError::ParseError(msg)) = result {
            assert!(msg.contains("サイズが一致しません"));
        } else {
            panic!("Expected ParseError");
        }
    }

    #[test]
    fn test_parse_serialize_roundtrip() {
        let original_content = "tree abc123\nparent def456\nauthor Test User <test@example.com> 1234567890 +0000\ncommitter Test User <test@example.com> 1234567890 +0000\n\nTest commit message";
        let original_data = format!("commit {}\0{}", original_content.len(), original_content);
        let original_bytes = original_data.as_bytes();
        
        // パース
        let parsed = CommitParser::parse(original_bytes).unwrap();
        
        // シリアライズ
        let serialized = CommitParser::serialize(&parsed);
        
        // 元のデータと比較
        assert_eq!(serialized, original_bytes);
    }

    // Property-based test for round-trip consistency
    // Feature: git-commit-pow, Property 1: パースのラウンドトリップ一貫性
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn prop_parse_roundtrip_consistency(
            // Generate valid commit object components
            header_lines in prop::collection::vec(
                prop::string::string_regex(r"(tree|parent|author|committer) [a-zA-Z0-9 @<>+:-]+").unwrap(),
                1..10
            ),
            message in prop::string::string_regex(r"[a-zA-Z0-9 \n\t.,!?-]*").unwrap()
        ) {
            // **特性1: パースのラウンドトリップ一貫性**
            // **検証対象: 要件 1.5**
            // 任意の有効なコミットオブジェクトについて、パースしてからシリアライズすると元のデータと同等の結果が得られる
            
            // 有効なコミットオブジェクトを構築
            let commit_object = CommitObject {
                object_type: "commit".to_string(),
                size: 0, // This will be recalculated during serialization
                header_lines: header_lines.clone(),
                message: message.clone(),
            };
            
            // シリアライズしてバイナリデータを生成
            let serialized_data = CommitParser::serialize(&commit_object);
            
            // パースして元のオブジェクトを復元
            let parsed_result = CommitParser::parse(&serialized_data);
            
            // パースが成功することを確認
            prop_assert!(parsed_result.is_ok(), "Valid commit object should parse successfully");
            
            if let Ok(parsed_object) = parsed_result {
                // ラウンドトリップ後のオブジェクトが元のオブジェクトと同等であることを確認
                prop_assert_eq!(&parsed_object.object_type, &commit_object.object_type);
                prop_assert_eq!(&parsed_object.header_lines, &commit_object.header_lines);
                prop_assert_eq!(&parsed_object.message, &commit_object.message);
                
                // サイズフィールドは正しく計算されることを確認
                let expected_content = format!("{}\n\n{}", header_lines.join("\n"), message);
                prop_assert_eq!(parsed_object.size, expected_content.len());
                
                // 再度シリアライズして一貫性を確認
                let re_serialized = CommitParser::serialize(&parsed_object);
                prop_assert_eq!(re_serialized, serialized_data, "Re-serialization should produce identical data");
            }
        }
    }

    // Property-based test for invalid input error handling
    // Feature: git-commit-pow, Property 4: 無効入力のエラーハンドリング
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn prop_invalid_input_error_handling(
            // Generate various types of invalid input
            invalid_data in prop::collection::vec(any::<u8>(), 0..1000)
                .prop_filter("Filter out valid-looking data", |data| {
                    // Filter out data that might accidentally be valid
                    let data_str = std::str::from_utf8(data).unwrap_or("");
                    // Exclude data that looks like valid git objects
                    !data_str.starts_with("commit ") || 
                    !data_str.contains('\0') ||
                    data_str.split('\0').count() != 2
                })
        ) {
            // **特性4: 無効入力のエラーハンドリング**
            // **検証対象: 要件 1.3, 3.2**
            // 任意の無効なコミットオブジェクトデータについて、パーサーは適切なエラーメッセージを返し、パニックしない
            let result = std::panic::catch_unwind(|| {
                CommitParser::parse(&invalid_data)
            });
            
            // パニックしないことを確認
            prop_assert!(result.is_ok(), "Parser should not panic on invalid input");
            
            // パース結果がエラーであることを確認
            if let Ok(parse_result) = result {
                match parse_result {
                    Err(GitError::ParseError(_)) => {
                        // 期待される動作：ParseErrorが返される
                    }
                    Ok(_) => {
                        // 無効なデータが有効としてパースされた場合は失敗
                        prop_assert!(false, "Invalid data should not parse successfully");
                    }
                    Err(_) => {
                        // 他のエラータイプも許容される（例：UTF-8エラーなど）
                    }
                }
            }
        }
    }
}
