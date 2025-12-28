use sha1::{Sha1, Digest};
use crate::{CommitObject, CommitSerializer};

/// SHA-1ハッシュの計算を行う
pub struct HashCalculator;

impl HashCalculator {
    /// バイナリデータからSHA-1ハッシュを計算する
    /// Gitの標準的な方法に従い、未圧縮のgit objectバイナリデータのSHA-1を計算する
    pub fn calculate_sha1(data: &[u8]) -> String {
        let mut hasher = Sha1::new();
        hasher.update(data);
        let result = hasher.finalize();
        
        // ハッシュを16進文字列として返す
        format!("{:x}", result)
    }

    /// CommitObjectからSHA-1ハッシュを計算する
    /// CommitObjectをシリアライズしてからハッシュを計算する
    pub fn calculate_commit_hash(commit: &CommitObject) -> String {
        let serialized_data = CommitSerializer::serialize(commit);
        Self::calculate_sha1(&serialized_data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::Config as ProptestConfig;

    #[test]
    fn test_calculate_sha1_deterministic() {
        let data = b"test data";
        let hash1 = HashCalculator::calculate_sha1(data);
        let hash2 = HashCalculator::calculate_sha1(data);
        
        // 同じ入力に対して同じハッシュが生成されることを確認
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 40); // SHA-1は40文字の16進文字列
    }

    #[test]
    fn test_calculate_sha1_known_value() {
        // 既知の値でテスト
        let data = b"hello world";
        let hash = HashCalculator::calculate_sha1(data);
        
        // "hello world"のSHA-1ハッシュは既知の値
        assert_eq!(hash, "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed");
    }

    #[test]
    fn test_calculate_sha1_empty_data() {
        let data = b"";
        let hash = HashCalculator::calculate_sha1(data);
        
        // 空データのSHA-1ハッシュは既知の値
        assert_eq!(hash, "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(hash.len(), 40);
    }

    #[test]
    fn test_calculate_commit_hash() {
        let commit = CommitObject {
            object_type: "commit".to_string(),
            size: 0, // シリアライゼーション時に再計算される
            header_lines: vec![
                "tree abc123def456".to_string(),
                "author Test User <test@example.com> 1234567890 +0000".to_string(),
                "committer Test User <test@example.com> 1234567890 +0000".to_string(),
            ],
            message: "Test commit".to_string(),
        };

        let hash1 = HashCalculator::calculate_commit_hash(&commit);
        let hash2 = HashCalculator::calculate_commit_hash(&commit);
        
        // 同じコミットオブジェクトに対して同じハッシュが生成されることを確認
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 40);
        
        // ハッシュが16進文字列であることを確認
        assert!(hash1.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_known_commit_object_hash() {
        use crate::GitObjectReader;
        let file_path = ".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29";
        let decompressed_data = GitObjectReader::read_object(file_path)
            .expect("既知のコミットオブジェクトファイルの読み込みに失敗");
        let calculated_hash = HashCalculator::calculate_sha1(&decompressed_data);
        // Git objectはハッシュ値をファイルパスにしている
        assert_eq!(calculated_hash, "00000001ae5cdc2a940a0e8702a9c7a169e43b29",
            "計算されたハッシュが期待値と一致しません。Gitオブジェクトの形式またはハッシュ計算に問題がある可能性があります");
    }

    // Property-based test for hash calculation determinism
    // Feature: git-commit-pow, Property 2: ハッシュ計算の決定性
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn prop_hash_calculation_determinism(
            // Generate arbitrary binary data
            data in prop::collection::vec(any::<u8>(), 0..10000)
        ) {
            // **特性2: ハッシュ計算の決定性**
            // **検証対象: 要件 2.4**
            // 任意のバイナリデータについて、同じ入力に対するSHA-1ハッシュ計算は常に同じ結果を返す
            
            // 同じデータに対して複数回ハッシュを計算
            let hash1 = HashCalculator::calculate_sha1(&data);
            let hash2 = HashCalculator::calculate_sha1(&data);
            let hash3 = HashCalculator::calculate_sha1(&data);
            
            // すべてのハッシュが同じであることを確認（決定性）
            prop_assert_eq!(&hash1, &hash2, "Hash calculation should be deterministic");
            prop_assert_eq!(&hash2, &hash3, "Hash calculation should be deterministic");
            
            // ハッシュが正しい形式であることを確認
            prop_assert_eq!(hash1.len(), 40, "SHA-1 hash should be 40 characters long");
            prop_assert!(hash1.chars().all(|c| c.is_ascii_hexdigit()),
                "Hash should contain only hexadecimal characters");
            
            // 空でないデータの場合、ハッシュは空でないことを確認
            if !data.is_empty() {
                prop_assert!(!hash1.is_empty(), "Hash should not be empty for non-empty input");
            }
        }
    }

    // Property-based test for hash calculation feasibility
    // Feature: git-commit-pow, Property 5: ハッシュ計算の実行可能性
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn prop_hash_calculation_feasibility(
            // Generate valid commit object components
            header_lines in prop::collection::vec(
                prop::string::string_regex(r"(tree|parent|author|committer) [a-zA-Z0-9 @<>+:-]+").unwrap(),
                1..10
            ),
            message in prop::string::string_regex(r"[a-zA-Z0-9 \n\t.,!?-]*").unwrap()
        ) {
            // **特性5: ハッシュ計算の実行可能性**
            // **検証対象: 要件 2.1**
            // 任意のパースされたコミットオブジェクトについて、SHA-1ハッシュが正常に計算される
            
            // 有効なコミットオブジェクトを構築
            let commit_object = CommitObject {
                object_type: "commit".to_string(),
                size: 0, // This will be recalculated during serialization
                header_lines: header_lines.clone(),
                message: message.clone(),
            };
            
            // ハッシュ計算が正常に実行されることを確認
            let result = std::panic::catch_unwind(|| {
                HashCalculator::calculate_commit_hash(&commit_object)
            });
            
            // パニックしないことを確認
            prop_assert!(result.is_ok(), "Hash calculation should not panic for valid commit objects");
            
            if let Ok(hash) = result {
                // ハッシュが正しい形式であることを確認
                prop_assert_eq!(hash.len(), 40, "SHA-1 hash should be 40 characters long");
                prop_assert!(hash.chars().all(|c| c.is_ascii_hexdigit()), 
                    "Hash should contain only hexadecimal characters");
                prop_assert!(!hash.is_empty(), "Hash should not be empty");
                
                // ハッシュが小文字の16進文字列であることを確認
                prop_assert!(hash.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()), 
                    "Hash should be lowercase hexadecimal");
                
                // 同じコミットオブジェクトに対して再度計算しても同じ結果が得られることを確認
                let hash2 = HashCalculator::calculate_commit_hash(&commit_object);
                prop_assert_eq!(hash, hash2, "Hash calculation should be deterministic for the same commit object");
            }
        }
    }
}
