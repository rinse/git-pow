use crate::commit_object::CommitObject;
use crate::error::GitError;

pub fn update_pow(commit: CommitObject, nonce: &str) -> Result<CommitObject, GitError> {
    validate_inputs(&commit, nonce)?;
    let message_without_pow = strip_pow(&commit.message);
    let updated_message = append_pow(&message_without_pow, nonce);
    let updated_size = calculate_size(&commit.header_lines, &updated_message);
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
        
        let result = update_pow(commit, nonce);
        assert!(result.is_ok());
        
        let updated_commit = result.unwrap();
        assert!(updated_commit.message.contains("pow: test_nonce"));
        assert!(updated_commit.message.contains("Initial commit"));
    }

    #[test]
    fn test_empty_nonce_error() {
        let commit = create_test_commit();
        let result = update_pow(commit, "");
        assert!(matches!(result, Err(GitError::EmptyNonce)));
    }

    #[test]
    fn test_invalid_object_type_error() {
        let mut commit = create_test_commit();
        commit.object_type = "tree".to_string();
        
        let result = update_pow(commit, "test_nonce");
        assert!(matches!(result, Err(GitError::InvalidCommitObject(_))));
    }

    #[test]
    fn test_strip_pow_removes_existing_pow() {
        let message_with_pow = "Initial commit\n\npow: old_nonce";
        let result = strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit");
    }

    #[test]
    fn test_strip_pow_removes_last_pow_only() {
        // 要件 2.5: 複数のpow行が存在する場合、最後のpow行のみが置き換えられる
        let message_with_multiple_pow = "Initial commit\n\npow: first_nonce\n\nSome other text\n\npow: last_nonce";
        let result = strip_pow(message_with_multiple_pow);
        assert_eq!(result, "Initial commit\n\npow: first_nonce\n\nSome other text");
    }

    #[test]
    fn test_strip_pow_detects_pow_lines() {
        // 要件 2.4: pow行の検出は`pow: `で始まる行を対象とする
        let message_with_pow = "Initial commit\n\npow: test_nonce\n";
        let result = strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit\n");
        
        // pow:で始まるが空白がない行は検出されない
        let message_with_invalid_pow = "Initial commit\n\npow:invalid_format\n";
        let result = strip_pow(message_with_invalid_pow);
        assert_eq!(result, "Initial commit\n\npow:invalid_format\n");
    }

    #[test]
    fn test_strip_pow_preserves_other_content() {
        let message_with_pow = "Initial commit\n\nSome important text\n\npow: old_nonce";
        let result = strip_pow(message_with_pow);
        assert_eq!(result, "Initial commit\n\nSome important text");
    }

    #[test]
    fn test_strip_pow_handles_empty_message() {
        let empty_message = "";
        let result = strip_pow(empty_message);
        assert_eq!(result, "");
    }

    #[test]
    fn test_strip_pow_handles_message_without_pow() {
        let message_without_pow = "Initial commit\n\nSome text";
        let result = strip_pow(message_without_pow);
        assert_eq!(result, "Initial commit\n\nSome text");
    }

    #[test]
    fn test_append_pow_format() {
        let message = "Initial commit";
        let nonce = "test_nonce";
        let result = append_pow(message, nonce);
        assert_eq!(result, "Initial commit\n\npow: test_nonce\n");
        
        // 改行で終わるメッセージのテスト
        let message_with_newline = "Initial commit\n";
        let result_with_newline = append_pow(message_with_newline, nonce);
        assert_eq!(result_with_newline, "Initial commit\n\npow: test_nonce\n");
    }
}
