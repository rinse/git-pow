use std::fmt;

/// システムで発生する可能性のあるエラー型
#[derive(Debug)]
pub enum GitError {
    FileNotFound(String),
    PermissionDenied(String),
    DecompressionError(String),
    ParseError(String),
    HashMismatch { expected: String, actual: String },
    EmptyNonce,
    InvalidCommitObject(String),
    SizeCalculationError(String),
    IoError(String),
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitError::FileNotFound(path) => write!(f, "ファイルが見つかりません: {}", path),
            GitError::PermissionDenied(path) => write!(f, "ファイルへのアクセス権限がありません: {}", path),
            GitError::DecompressionError(msg) => write!(f, "解凍エラー: {}", msg),
            GitError::ParseError(msg) => write!(f, "パースエラー: {}", msg),
            GitError::HashMismatch { expected, actual } => {
                write!(f, "ハッシュが一致しません。期待値: {}, 実際の値: {}", expected, actual)
            }
            GitError::EmptyNonce => write!(f, "nonce文字列が空です"),
            GitError::InvalidCommitObject(msg) => write!(f, "無効なCommitObject: {}", msg),
            GitError::SizeCalculationError(msg) => write!(f, "サイズ計算エラー: {}", msg),
            GitError::IoError(msg) => write!(f, "IOエラー: {}", msg),
        }
    }
}

impl std::error::Error for GitError {}
