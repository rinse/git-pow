mod error;
mod commit_object;
mod hash;

pub use error::GitError;
pub use commit_object::{CommitObject, serializer};
pub use hash::sha1;

fn main() {
    // RUST_BACKTRACE=full cargo run -- <COMMIT_SHA> 7 0
    let args = std::env::args().collect::<Vec<String>>();
    let commit_hash: &str = &args[1];
    // how many leading zeros are required;
    let difficulty: usize = args[2].parse::<usize>().unwrap();
    let nonce: u64 = args[3].parse::<u64>().unwrap();
    // 2 character represents for 1 byte: 00..FF
    // 1 character represents higher 4 bits or lower 4 bits of a byte.
    let whole_bytes = difficulty / 2;
    let no_need_higher_bits = difficulty % 2 == 0;
    match run_integration(commit_hash, nonce, |hash|
        // difficultyが奇数のときはhigher 4 bitsが0であることを確認する
        hash[0..whole_bytes].iter().all(|n| *n == 0) && (no_need_higher_bits || hash[whole_bytes] >> 4 == 0)
    ) {
        Ok(new_hash) => {
            eprintln!("統合処理が完了しました");
            eprintln!("元のハッシュ: {}", commit_hash);
            eprintln!("新しいハッシュ: {}", new_hash);
            println!("{}", new_hash);
        }
        Err(e) => {
            eprintln!("統合処理でエラーが発生しました: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_integration(commit_hash: &str, nonce: u64, pred: impl Fn(&[u8]) -> bool) -> Result<String, GitError> {
    let object_path = format!(".git/objects/{}/{}", &commit_hash[0..2], &commit_hash[2..]);
    let raw_data = commit_object::read(&object_path)?;
    // メモリの動的確保を避ける
    let mut commit_object = commit_object::parse(&raw_data)?;
    let mut nonce_hex = String::with_capacity(16);
    let mut serialized: Vec<u8> = Vec::with_capacity(commit_object.size + 100);
    for pow_nonce in nonce..=u64::MAX {
        nonce_hex.clear();
        use std::fmt::Write;
        write!(&mut nonce_hex, "{:016x}", pow_nonce).unwrap();
        commit_object = commit_object::update_pow(commit_object, &nonce_hex)?;
        serialized = serializer::serialize_in_place(&commit_object, serialized);
        let new_hash = hash::sha1(&serialized);
        if pred(&new_hash) {
            let saved_hash = commit_object::write(&commit_object, Some(".git"))?;
            eprintln!("保存完了: .git/objects/{}/{}", &saved_hash[0..2], &saved_hash[2..]);
            eprintln!("使用されたnonce: {} (0x{:016x})", pow_nonce, pow_nonce);
            return Ok(saved_hash);
        }
        if pow_nonce % 1000000 == 0 {
            eprintln!("試行回数: {}, 現在のハッシュ: {}", pow_nonce, hash::format_hash(&new_hash));
        }
    }
    Err(GitError::InvalidCommitObject(
        "PoW計算でu64の最大値に達しました".to_string()
    ))
}
