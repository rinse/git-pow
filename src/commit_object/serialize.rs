use super::CommitObject;

/// CommitObjectのシリアライゼーション機能を提供する
pub struct CommitSerializer;

impl CommitSerializer {
    /// CommitObjectを元のバイナリ形式にシリアライズする
    pub fn serialize(commit: &CommitObject) -> Vec<u8> {
        // コンテンツ部分を構築（ヘッダー行 + 空行 + メッセージ）
        let mut content = String::new();
        
        // ヘッダー行を追加
        for header_line in &commit.header_lines {
            content.push_str(header_line);
            content.push('\n');
        }
        
        // 空行を追加（ヘッダーとメッセージの区切り）
        content.push('\n');
        
        // メッセージを追加
        content.push_str(&commit.message);
        
        // Gitオブジェクト形式: "<type> <size>\0<content>"
        let header = format!("{} {}", commit.object_type, content.len());
        let mut result = Vec::new();
        
        // ヘッダーを追加
        result.extend_from_slice(header.as_bytes());
        
        // ヌル文字を追加
        result.push(0);
        
        // コンテンツを追加
        result.extend_from_slice(content.as_bytes());
        
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_commit_object() {
        let commit = CommitObject {
            object_type: "commit".to_string(),
            size: 123, // This will be recalculated during serialization
            header_lines: vec![
                "tree abc123".to_string(),
                "parent def456".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Test commit message".to_string(),
        };
        
        let serialized = CommitSerializer::serialize(&commit);
        let serialized_str = std::str::from_utf8(&serialized).unwrap();
        
        // 期待される形式: "commit <size>\0<content>"
        assert!(serialized_str.starts_with("commit "));
        assert!(serialized_str.contains('\0'));
        
        // ヌル文字で分割してヘッダーとコンテンツを確認
        let parts: Vec<&str> = serialized_str.split('\0').collect();
        assert_eq!(parts.len(), 2);
        
        let header = parts[0];
        let content = parts[1];
        
        // ヘッダーの形式を確認
        let header_parts: Vec<&str> = header.split_whitespace().collect();
        assert_eq!(header_parts[0], "commit");
        assert_eq!(header_parts[1].parse::<usize>().unwrap(), content.len());
        
        // コンテンツの構造を確認
        assert!(content.contains("tree abc123"));
        assert!(content.contains("parent def456"));
        assert!(content.contains("author Test User"));
        assert!(content.contains("committer Test User"));
        assert!(content.contains("Test commit message"));
    }
}
