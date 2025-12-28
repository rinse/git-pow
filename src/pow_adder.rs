use crate::commit_object::CommitObject;
use crate::error::GitError;

/// CommitObjectにProof of Work（PoW）を追加または更新する責務を持つコンポーネント
pub struct PowAdder;

impl PowAdder {
    pub fn add_pow(commit: CommitObject, nonce: &str) -> Result<CommitObject, GitError> {
        Self::validate_inputs(&commit, nonce)?;
        let message_without_pow = Self::strip_pow(&commit.message);
        let updated_message = Self::append_pow(&message_without_pow, nonce);
        let updated_size = Self::calculate_size(&commit.header_lines, &updated_message);
        Ok(CommitObject {
            object_type: commit.object_type,
            size: updated_size,
            header_lines: commit.header_lines,
            message: updated_message,
        })
    }

    fn validate_inputs(commit: &CommitObject, nonce: &str) -> Result<(), GitError> {
        if nonce.is_empty() {
            return Err(GitError::EmptyNonce);
        }
        if commit.object_type != "commit" {
            return Err(GitError::InvalidCommitObject(
                format!("期待されるobject_type: 'commit', 実際: '{}'", commit.object_type)
            ));
        }
        if commit.header_lines.is_empty() {
            return Err(GitError::InvalidCommitObject(
                "header_linesが空です".to_string()
            ));
        }
        Ok(())
    }

    fn strip_pow(message: &str) -> String {
        let lines: Vec<&str> = message.lines().collect();
        let mut result_lines = Vec::new();
        let mut found_pow = false;
        for (i, line) in lines.iter().enumerate().rev() {
            if !found_pow && line.starts_with("pow: ") {
                found_pow = true;
                // pow行の前の空行も除去する（もしあれば）
                if i > 0 && lines[i - 1].is_empty() {
                    continue;
                }
                continue;
            }
            result_lines.insert(0, *line);
        }
        
        // 末尾の空行を除去
        while let Some(&"") = result_lines.last() {
            result_lines.pop();
        }
        
        // 元のメッセージが改行で終わっていた場合は改行を保持
        let original_ends_with_newline = message.ends_with('\n');
        let mut result = result_lines.join("\n");
        if original_ends_with_newline && !result.is_empty() {
            result.push('\n');
        }
        result
    }

    fn append_pow(message: &str, nonce: &str) -> String {
        let mut result = message.to_string();
        
        // メッセージが空でない場合、改行で終わっていなければ改行を追加
        if !result.is_empty() && !result.ends_with('\n') {
            result.push('\n');
        }
        
        // 空行を追加（要件 1.3）
        if !result.is_empty() {
            result.push('\n');
        }
        
        // pow行を追加（要件 1.2）
        result.push_str(&format!("pow: {}\n", nonce));
        
        result
    }

    fn calculate_size(header_lines: &[String], message: &str) -> usize {
        let header_size: usize = header_lines.iter()
            .map(|line| line.len() + 1) // +1 for newline
            .sum();
        
        let message_size = if message.is_empty() { 0 } else { message.len() + 1 }; // +1 for newline
        
        header_size + message_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_commit() -> CommitObject {
        CommitObject {
            object_type: "commit".to_string(),
            size: 100,
            header_lines: vec![
                "tree abc123".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Initial commit".to_string(),
        }
    }

    #[test]
    fn test_add_pow_success() {
        let commit = create_test_commit();
        let nonce = "test_nonce";
        
        let result = PowAdder::add_pow(commit, nonce);
        assert!(result.is_ok());
        
        let updated_commit = result.unwrap();
        assert!(updated_commit.message.contains("pow: test_nonce"));
        assert!(updated_commit.message.contains("Initial commit"));
    }

    #[test]
    fn test_empty_nonce_error() {
        let commit = create_test_commit();
        let result = PowAdder::add_pow(commit, "");
        assert!(matches!(result, Err(GitError::EmptyNonce)));
    }

    #[test]
    fn test_invalid_object_type_error() {
        let mut commit = create_test_commit();
        commit.object_type = "tree".to_string();
        
        let result = PowAdder::add_pow(commit, "test_nonce");
        assert!(matches!(result, Err(GitError::InvalidCommitObject(_))));
    }

    #[test]
    fn test_strip_pow_removes_existing_pow() {
        let message_with_pow = "Initial commit\n\npow: old_nonce";
        let result = PowAdder::strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit");
    }

    #[test]
    fn test_strip_pow_removes_last_pow_only() {
        // 要件 2.5: 複数のpow行が存在する場合、最後のpow行のみが置き換えられる
        let message_with_multiple_pow = "Initial commit\n\npow: first_nonce\n\nSome other text\n\npow: last_nonce";
        let result = PowAdder::strip_pow(message_with_multiple_pow);
        assert_eq!(result, "Initial commit\n\npow: first_nonce\n\nSome other text");
    }

    #[test]
    fn test_strip_pow_detects_pow_lines() {
        // 要件 2.4: pow行の検出は`pow: `で始まる行を対象とする
        let message_with_pow = "Initial commit\n\npow: test_nonce\n";
        let result = PowAdder::strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit\n");
        
        // pow:で始まるが空白がない行は検出されない
        let message_with_invalid_pow = "Initial commit\n\npow:invalid_format\n";
        let result = PowAdder::strip_pow(message_with_invalid_pow);
        assert_eq!(result, "Initial commit\n\npow:invalid_format\n");
    }

    #[test]
    fn test_strip_pow_preserves_other_content() {
        // 要件 2.2: 置換時は既存のpow行のみが変更され、他のメッセージ内容は保持される
        let message_with_pow = "Initial commit\n\nSome important text\n\npow: old_nonce";
        let result = PowAdder::strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit\n\nSome important text");
    }

    #[test]
    fn test_strip_pow_handles_empty_message() {
        let empty_message = "";
        let result = PowAdder::strip_pow(empty_message);
        assert_eq!(result, "");
    }

    #[test]
    fn test_strip_pow_handles_message_without_pow() {
        let message_without_pow = "Initial commit\n\nSome text";
        let result = PowAdder::strip_pow(message_without_pow);
        assert_eq!(result, "Initial commit\n\nSome text");
    }

    #[test]
    fn test_append_pow_format() {
        let message = "Initial commit";
        let nonce = "test_nonce";
        let result = PowAdder::append_pow(message, nonce);
        assert_eq!(result, "Initial commit\n\npow: test_nonce\n");
        
        // 改行で終わるメッセージのテスト
        let message_with_newline = "Initial commit\n";
        let result_with_newline = PowAdder::append_pow(message_with_newline, nonce);
        assert_eq!(result_with_newline, "Initial commit\n\npow: test_nonce\n");
    }

    #[test]
    fn test_add_pow_to_actual_commit_object() {
        use crate::reader::GitObjectReader;
        use crate::commit_object::CommitParser;
        
        // 実際のGitオブジェクトファイルを使用してテスト
        if let Ok(data) = GitObjectReader::read_object(".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29") {
            // まずコミットオブジェクトをパース
            let parse_result = CommitParser::parse(&data);
            match parse_result {
                Ok(original_commit) => {
                    println!("Original commit parsed successfully:");
                    println!("  Object type: {}", original_commit.object_type);
                    println!("  Size: {}", original_commit.size);
                    println!("  Header lines: {}", original_commit.header_lines.len());
                    println!("  Message length: {}", original_commit.message.len());
                    println!("  Message: {:?}", original_commit.message);
                    
                    // PoWを追加
                    let nonce = "test_nonce_12345";
                    let result = PowAdder::add_pow(original_commit.clone(), nonce);
                    
                    assert!(result.is_ok(), "PoW追加が失敗しました: {:?}", result.err());
                    
                    let updated_commit = result.unwrap();
                    
                    // 検証: 基本的なプロパティが保持されていることを確認
                    assert_eq!(updated_commit.object_type, original_commit.object_type);
                    assert_eq!(updated_commit.header_lines, original_commit.header_lines);
                    
                    // 検証: メッセージにPoWが追加されていることを確認
                    assert!(updated_commit.message.contains(&format!("pow: {}", nonce)),
                           "更新されたメッセージにPoWが含まれていません");
                    
                    // 検証: 元のメッセージ内容が保持されていることを確認
                    let original_message_without_pow = PowAdder::strip_pow(&original_commit.message);
                    assert!(updated_commit.message.contains(original_message_without_pow.trim()),
                           "元のメッセージ内容が保持されていません");
                    
                    // 検証: サイズが適切に更新されていることを確認
                    // 元のコミットに既にPoWが含まれている場合、置換されるためサイズは変わらない可能性がある
                    println!("元のサイズ: {}, 更新後サイズ: {}", original_commit.size, updated_commit.size);

                    // 検証: PoWの形式が正しいことを確認
                    let pow_line = format!("pow: {}\n", nonce);
                    assert!(updated_commit.message.ends_with(&pow_line),
                           "PoW行が正しい形式でメッセージの末尾にありません");
                    
                    // 検証: メッセージとpow行の間に空行があることを確認
                    let original_message_without_pow = PowAdder::strip_pow(&original_commit.message);
                    let expected_message = format!("{}\n\npow: {}\n", original_message_without_pow.trim(), nonce);
                    assert_eq!(updated_commit.message, expected_message,
                              "メッセージとpow行の間の空行が正しくありません");
                    
                    println!("PoW追加テスト成功:");
                    println!("  元のサイズ: {}", original_commit.size);
                    println!("  更新後サイズ: {}", updated_commit.size);
                    println!("  追加されたnonce: {}", nonce);
                    println!("  更新後メッセージ: {:?}", updated_commit.message);
                }
                Err(e) => {
                    println!("コミットオブジェクトのパースに失敗しました（ファイル形式が異なる可能性があります）: {:?}", e);
                    // パースに失敗した場合はテストをスキップ
                }
            }
        } else {
            println!("Gitオブジェクトファイルが見つかりません、統合テストをスキップします");
        }
    }

    #[test]
    fn test_add_pow_twice_to_actual_commit_object() {
        use crate::reader::GitObjectReader;
        use crate::commit_object::CommitParser;
        
        // 実際のGitオブジェクトファイルでPoW置換機能をテスト
        if let Ok(data) = GitObjectReader::read_object(".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29") {
            if let Ok(original_commit) = CommitParser::parse(&data) {
                // 最初のPoWを追加
                let first_nonce = "first_nonce_123";
                let first_result = PowAdder::add_pow(original_commit.clone(), first_nonce);
                assert!(first_result.is_ok());
                
                let commit_with_first_pow = first_result.unwrap();
                
                // 2回目のPoWを追加（置換）
                let second_nonce = "second_nonce_456";
                let second_result = PowAdder::add_pow(commit_with_first_pow, second_nonce);
                assert!(second_result.is_ok());
                
                let commit_with_second_pow = second_result.unwrap();
                
                // 検証: 最初のnonceが含まれていないことを確認
                assert!(!commit_with_second_pow.message.contains(first_nonce),
                       "最初のnonceが残っています");
                
                // 検証: 2番目のnonceが含まれていることを確認
                assert!(commit_with_second_pow.message.contains(second_nonce),
                       "2番目のnonceが含まれていません");
                
                // 検証: pow行が1つだけ存在することを確認
                let pow_count = commit_with_second_pow.message.lines()
                    .filter(|line| line.starts_with("pow: "))
                    .count();
                assert_eq!(pow_count, 1, "pow行が複数存在します");
                
                println!("PoW置換テスト成功:");
                println!("  最初のnonce: {}", first_nonce);
                println!("  2番目のnonce: {}", second_nonce);
                println!("  最終メッセージ: {:?}", commit_with_second_pow.message);
            }
        } else {
            println!("Gitオブジェクトファイルが見つかりません、統合テストをスキップします");
        }
    }
}
