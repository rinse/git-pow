use crate::commit_object::CommitObject;
use crate::error::GitError;

const POW_LABEL: &str = "pow: ";

/**
 * なるべく動的メモリ確保を行わない。
 *
 * 新規にpowを追加するときは動的メモリ確保が起こる。
 * powを追加するときは動的メモリ確保が起こらない。
 */
pub fn update_pow(commit: CommitObject, nonce: &str) -> Result<CommitObject, GitError> {
    validate_inputs(&commit)?;
    let message = commit.message;
    let new_message = if contains_pow(POW_LABEL, &message) {
        replace_pow(POW_LABEL, message, nonce)
            .expect("message must contain pow.")
    } else {
        append_pow(&message, nonce)
    };
    let updated_size = calculate_size(&commit.header_lines, &new_message);
    Ok(CommitObject {
        object_type: commit.object_type,
        size: updated_size,
        header_lines: commit.header_lines,
        message: new_message,
    })
}

fn validate_inputs(commit: &CommitObject) -> Result<(), GitError> {
    if commit.object_type != "commit" {
        return Err(GitError::InvalidCommitObject(
            format!("Expected object_type: 'commit', actual: '{}'", commit.object_type)
        ));
    }
    Ok(())
}

fn append_pow(message: &str, nonce: &str) -> String {
    let mut result = message.to_string();
    // メッセージが空でない場合、改行で終わっていなければ改行を追加
    if !result.is_empty() && !result.ends_with('\n') {
        result.push('\n');
    }
    if !result.is_empty() {
        result.push('\n');
    }
    result.push_str(&format!("pow: {}\n", nonce));
    result
}

// In-place update PoW.
fn replace_pow(pow_label: &str, mut message: String, nonce: &str) -> Option<String> {
    let index_pow = message.rfind(pow_label)?;
    let pow = &mut message[index_pow + pow_label.len()..];
    unsafe {
        let bytes_pow: &mut [u8] = pow.as_bytes_mut();
        let bytes_nonce = nonce.as_bytes();
        debug_assert_eq!(bytes_pow.len() - 1, bytes_nonce.len()); // bytes_pow ends with a newline.
        for i in 0..bytes_nonce.len() {
            bytes_pow[i] = bytes_nonce[i];
        }
    }
    return Some(message);
}

fn contains_pow(pow_label: &str, message: &str) -> bool {
    message.rfind(pow_label).is_some()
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
            message: "Initial commit\n".to_string(),
        }
    }

    #[test]
    fn test_add_pow_success() {
        let commit = create_test_commit();
        let nonce = "test_nonce";
        let actual = update_pow(commit, nonce).unwrap();
        let expect = CommitObject {
            object_type: "commit".to_string(),
            size: 154,
            header_lines: vec![
                "tree abc123".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Initial commit\n\npow: test_nonce\n".to_string(),
        };
        assert_eq!(actual, expect);
    }

    #[test]
    fn test_invalid_object_type_error() {
        let mut commit = create_test_commit();
        commit.object_type = "tree".to_string();
        let actual = update_pow(commit, "test_nonce");
        assert!(matches!(actual, Err(GitError::InvalidCommitObject(_))));
    }

    #[test]
    fn test_replace_pow() {
        let message = "Hello World\n\npow: 0000000000000000\n".to_string();
        let result = replace_pow("pow: ", message, "0000000000000001").unwrap();
        assert_eq!(result,  "Hello World\n\npow: 0000000000000001\n");
    }

    #[test]
    fn test_replace_pow_no_pow() {
        let message = "Hello World\n".to_string();
        let result = replace_pow("pow: ", message, "0000000000000001");
        assert_eq!(result, None);
    }

    #[test]
    fn test_contains_pow() {
        assert!(contains_pow(POW_LABEL, "Hello World\n\npow: 0000000000000001\n"));
    }

    #[test]
    fn test_not_contains_pow() {
        assert!(!contains_pow(POW_LABEL, "Hello World"));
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
