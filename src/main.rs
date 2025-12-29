mod error;
mod commit_object;
mod hash;

pub use error::GitError;
pub use commit_object::{CommitObject, serializer};
pub use hash::sha1;

fn main() {
    // RUST_BACKTRACE=full cargo run -- <COMMIT_SHA> 00000000 0
    let args = std::env::args().collect::<Vec<String>>();
    let commit_hash: &str = &args[1];
    let goal: &str = &args[2];
    let nonce: u64 = args[3].parse::<u64>().unwrap();
    match run_integration(commit_hash, nonce, |hash| hash.starts_with(goal)) {
        Ok(new_hash) => {
            println!("統合処理が完了しました");
            println!("元のハッシュ: {}", commit_hash);
            println!("新しいハッシュ: {}", new_hash);
        }
        Err(e) => {
            eprintln!("統合処理でエラーが発生しました: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_integration(commit_hash: &str, nonce: u64, pred: impl Fn(&str) -> bool) -> Result<String, GitError> {
    let object_path = format!(".git/objects/{}/{}", &commit_hash[0..2], &commit_hash[2..]);
    let raw_data = commit_object::read(&object_path)?;
    let commit_object = commit_object::parse(&raw_data)?;
    let mut pow_nonce: u64 = nonce;
    let mut nonce_hex = String::with_capacity(16);
    loop {
        nonce_hex.clear();
        use std::fmt::Write;
        write!(&mut nonce_hex, "{:016x}", pow_nonce).unwrap();
        
        let commit_with_pow = commit_object::update_pow(commit_object.clone(), &nonce_hex)?;
        let serialized_data = serializer::serialize(&commit_with_pow);
        let new_hash = hash::format_hash(&hash::sha1(&serialized_data));
        if pred(&new_hash) {
            let saved_hash = commit_object::write(&commit_with_pow, Some(".git"))?;
            println!("保存完了: .git/objects/{}/{}", &saved_hash[0..2], &saved_hash[2..]);
            println!("使用されたnonce: {} (0x{:016x})", pow_nonce, pow_nonce);
            return Ok(saved_hash);
        }
        pow_nonce += 1;
        if pow_nonce % 100000 == 0 {
            println!("試行回数: {}, 現在のハッシュ: {}", pow_nonce, new_hash);
        }
        if pow_nonce == u64::MAX {
            return Err(GitError::InvalidCommitObject(
                "PoW計算でu64の最大値に達しました".to_string()
            ));
        }
    }
}
