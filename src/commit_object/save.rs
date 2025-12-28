use std::fs;
use std::path::Path;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::Write;
use crate::commit_object::CommitObject;
use crate::commit_object::CommitSerializer;
use crate::hash::HashCalculator;
use crate::error::GitError;

/// Git objectを.git/objects/ディレクトリに保存する責務を持つコンポーネント
pub struct GitObjectSaver;

impl GitObjectSaver {
    pub fn save_commit_object(commit: &CommitObject, git_dir: Option<&str>) -> Result<String, GitError> {
        // CommitObjectをシリアライズ
        let serialized_data = CommitSerializer::serialize(commit);
        
        // ハッシュ値を計算
        let hash = HashCalculator::calculate_sha1(&serialized_data);
        
        // 保存先ディレクトリを構築
        let git_directory = git_dir.unwrap_or(".git");
        let objects_dir = format!("{}/objects", git_directory);
        let hash_prefix = &hash[0..2];
        let hash_suffix = &hash[2..];
        let object_dir = format!("{}/{}", objects_dir, hash_prefix);
        let object_path = format!("{}/{}", object_dir, hash_suffix);
        
        // ディレクトリを作成
        Self::ensure_directory_exists(&object_dir)?;
        
        // データを圧縮
        let compressed_data = Self::compress_data(&serialized_data)?;
        
        // ファイルに書き込み
        fs::write(&object_path, compressed_data)
            .map_err(|e| GitError::IoError(format!("オブジェクトファイルの書き込みに失敗: {}", e)))?;
        
        Ok(hash)
    }

    fn ensure_directory_exists(dir_path: &str) -> Result<(), GitError> {
        if !Path::new(dir_path).exists() {
            fs::create_dir_all(dir_path)
                .map_err(|e| GitError::IoError(format!("ディレクトリの作成に失敗: {}", e)))?;
        }
        Ok(())
    }

    fn compress_data(data: &[u8]) -> Result<Vec<u8>, GitError> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data)
            .map_err(|e| GitError::IoError(format!("データの圧縮に失敗: {}", e)))?;
        
        encoder.finish()
            .map_err(|e| GitError::IoError(format!("圧縮の完了に失敗: {}", e)))
    }
}
