#[derive(Debug, Clone, PartialEq)]
pub struct CommitObject {
    pub object_type: String,        // "commit"
    pub size: usize,                // オブジェクトサイズ
    pub header_lines: Vec<String>,  // tree, parent, author, committer行
    pub message: String,            // コミットメッセージ
}
