use std::io::Write;
use super::CommitObject;

pub fn serialize(commit: &CommitObject) -> Vec<u8> {
    // Gitオブジェクト形式: "<type> <size>\0<content>"
    let content = serialize_content(commit);
    let header = format!("{} {}", commit.object_type, commit.size);
    let mut result = Vec::new();
    result.extend_from_slice(header.as_bytes());
    result.push(0);
    result.extend_from_slice(content.as_bytes());
    result
}

fn serialize_content(commit: &CommitObject) -> String {
    let mut content = String::new();
    for header_line in &commit.header_lines {
        content.push_str(header_line);
        content.push('\n');
    }
    content.push('\n');
    content.push_str(&commit.message);
    content
}

// 動的メモリ確保を省いた効率的なバリアント
pub fn serialize_in_place(commit: &CommitObject, mut vec: Vec<u8>) -> Vec<u8> {
    // Gitオブジェクト形式: "<type> <size>\0<content>"
    vec.truncate(0);
    write!(&mut vec, "{} {}", commit.object_type, commit.size)
        .expect("Failed to write to vec.");
    vec.push(0);
    serialize_content_in_place(commit, vec)
}

fn serialize_content_in_place(commit: &CommitObject, mut vec: Vec<u8>) -> Vec<u8> {
    for header_line in &commit.header_lines {
        write!(&mut vec, "{}\n", header_line)
            .expect("Failed to write header lines to vec.");
    }
    write!(&mut vec, "\n{}", &commit.message)
        .expect("Failed to write commit messages to vec.");
    vec
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::Config as ProptestConfig;

    #[test]
    fn test_serialize_commit_object() {
        let commit = CommitObject {
            object_type: "commit".to_string(),
            size: 155,
            header_lines: vec![
                "tree abc123".to_string(),
                "parent def456".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Test commit message".to_string(),
        };
        let serialized = serialize(&commit);
        let serialized_str = std::str::from_utf8(&serialized).unwrap();

        // ヌル文字で分割してヘッダーとコンテンツを確認
        let parts: Vec<&str> = serialized_str.split('\0').collect();
        let header = parts[0];
        let content = parts[1];

        // ヘッダーの形式を確認
        let header_parts: Vec<&str> = header.split_whitespace().collect();
        assert_eq!(header_parts[0], "commit");
        assert_eq!(header_parts[1].parse::<usize>().unwrap(), content.as_bytes().len());

        // コンテンツの構造を確認
        assert!(content.contains("tree abc123"));
        assert!(content.contains("parent def456"));
        assert!(content.contains("author Test User"));
        assert!(content.contains("committer Test User"));
        assert!(content.contains("Test commit message"));
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn prop_serializers_produces_same_result(
            // Generate valid commit object components
            header_lines in prop::collection::vec(prop::string::string_regex(r"(tree|parent|author|committer) [a-zA-Z0-9 @<>+:-]+").unwrap(), 1..10),
            message in prop::string::string_regex(r"[a-zA-Z0-9 \n\t.,!?-]*").unwrap()
        ) {
            let commit_object = CommitObject {
                object_type: "commit".to_string(),
                size: header_lines.join("\n").as_bytes().len() + 1 + message.as_bytes().len() + 1, // 1 for newline
                header_lines: header_lines.clone(),
                message: message.clone(),
            };
            let left = serialize(&commit_object);
            let right = serialize_in_place(&commit_object, vec![]);
            prop_assert_eq!(left, right);
        }
    }
}
