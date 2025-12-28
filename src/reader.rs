use crate::error::GitError;
use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::{self, Read};

/// ファイルシステムからGitオブジェクトを読み込み、解凍する
pub struct GitObjectReader;

impl GitObjectReader {
    /// 指定されたパスからGitオブジェクトファイルを読み込み、zlib解凍を行う
    pub fn read_object(path: &str) -> Result<Vec<u8>, GitError> {
        // ファイルの存在確認とオープン
        let file = File::open(path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => GitError::FileNotFound(path.to_string()),
            io::ErrorKind::PermissionDenied => GitError::PermissionDenied(path.to_string()),
            _ => GitError::DecompressionError(format!("ファイルオープンエラー: {}", e)),
        })?;

        // zlib解凍
        let mut decoder = ZlibDecoder::new(file);
        let mut decompressed_data = Vec::new();
        
        decoder.read_to_end(&mut decompressed_data).map_err(|e| {
            GitError::DecompressionError(format!("zlib解凍に失敗しました: {}", e))
        })?;

        Ok(decompressed_data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn test_read_nonexistent_file() {
        // 存在しないファイルのエラーハンドリングをテスト
        let result = GitObjectReader::read_object("nonexistent_file_12345.txt");
        assert!(matches!(result, Err(GitError::FileNotFound(_))));
        
        if let Err(GitError::FileNotFound(path)) = result {
            assert_eq!(path, "nonexistent_file_12345.txt");
        }
    }

    #[test]
    fn test_read_actual_git_object() {
        // 有効なファイル読み込みをテスト - 実際のGitオブジェクトファイルを使用
        let result = GitObjectReader::read_object(".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29");
        
        match result {
            Ok(data) => {
                // データが正常に読み込まれ、解凍されたことを確認
                assert!(!data.is_empty(), "解凍されたデータが空です");
                
                // Gitオブジェクトの基本的な構造を確認
                let data_str = String::from_utf8_lossy(&data);
                
                // commitオブジェクトであることを確認
                assert!(data_str.starts_with("commit "), "commitオブジェクトではありません");
                
                // null文字でヘッダーとボディが分離されていることを確認
                assert!(data.contains(&0u8), "Gitオブジェクトの形式が正しくありません");
            }
            Err(e) => {
                panic!("Gitオブジェクトの読み込みに失敗しました: {}", e);
            }
        }
    }

    #[test]
    fn test_read_invalid_zlib_data() {
        // 無効なzlibデータのエラーハンドリングをテスト
        // テスト用の無効なファイルを作成
        let test_file = "test_invalid_zlib.tmp";
        let mut file = fs::File::create(test_file).expect("テストファイルの作成に失敗");
        file.write_all(b"invalid zlib data").expect("テストデータの書き込みに失敗");
        
        let result = GitObjectReader::read_object(test_file);
        
        // クリーンアップ
        let _ = fs::remove_file(test_file);
        
        // 解凍エラーが発生することを確認
        assert!(matches!(result, Err(GitError::DecompressionError(_))));
    }
}
