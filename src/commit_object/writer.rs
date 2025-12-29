use std::fs;
use std::path::Path;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::Write;

use crate::commit_object::CommitObject;
use crate::commit_object::serialize;
use crate::hash::sha1;
use crate::error::GitError;

pub fn write(commit: &CommitObject, git_dir: Option<&str>) -> Result<String, GitError> {
    let serialized_data = serialize(commit);
    let hash = crate::hash::format_hash(&sha1(&serialized_data));
    let compressed_data = compress_data(&serialized_data)?;

    let git_directory = git_dir.unwrap_or(".git");
    let objects_dir = format!("{}/objects", git_directory);
    let hash_prefix = &hash[0..2];
    let hash_suffix = &hash[2..];
    let object_dir = format!("{}/{}", objects_dir, hash_prefix);
    let object_path = format!("{}/{}", object_dir, hash_suffix);
    ensure_directory_exists(&object_dir)?;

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
