use crate::error::GitError;
use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::{self, Read};

pub fn read(path: &str) -> Result<Vec<u8>, GitError> {
    let file = File::open(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => GitError::FileNotFound(path.to_string()),
        io::ErrorKind::PermissionDenied => GitError::PermissionDenied(path.to_string()),
        _ => GitError::DecompressionError(format!("ファイルオープンエラー: {}", e)),
    })?;
    let mut decoder = ZlibDecoder::new(file);
    let mut decompressed_data = Vec::new();
    decoder.read_to_end(&mut decompressed_data).map_err(|e| {
        GitError::DecompressionError(format!("zlib解凍に失敗しました: {}", e))
    })?;
    Ok(decompressed_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn test_read_nonexistent_file() {
        // 存在しないファイルのエラーハンドリングをテスト
        let result = read("nonexistent_file_12345.txt");
        assert!(matches!(result, Err(GitError::FileNotFound(_))));
        if let Err(GitError::FileNotFound(path)) = result {
            assert_eq!(path, "nonexistent_file_12345.txt");
        }
    }

    #[test]
    fn test_read_invalid_zlib_data() {
        // 無効なzlibデータのエラーハンドリングをテスト
        // テスト用の無効なファイルを作成
        let test_file = "test_invalid_zlib.tmp";
        let mut file = fs::File::create(test_file).expect("テストファイルの作成に失敗");
        file.write_all(b"invalid zlib data").expect("テストデータの書き込みに失敗");
        let result = read(test_file);
        
        // クリーンアップ
        let _ = fs::remove_file(test_file);
        
        // 解凍エラーが発生することを確認
        assert!(matches!(result, Err(GitError::DecompressionError(_))));
    }
}
