mod error;
mod commit_object;
mod reader;
mod hash;
mod pow_adder;

pub use error::GitError;
pub use commit_object::{CommitObject, CommitParser, CommitSerializer, GitObjectSaver};
pub use reader::GitObjectReader;
pub use hash::HashCalculator;
pub use pow_adder::PowAdder;

fn main() {
    // RUST_BACKTRACE=full cargo run -- <COMMIT_SHA> 00000000 0
    let args = std::env::args().collect::<Vec<String>>();
    let commit_hash: &str = &args[1];
    let goal: &str = &args[2];
    let nonse: u64 = args[3].parse::<u64>().unwrap();
    match run_integration(commit_hash, nonse, |hash| hash.starts_with(goal)) {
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

fn run_integration(commit_hash: &str, nonse: u64, pred: impl Fn(&str) -> bool) -> Result<String, GitError> {
    let object_path = format!(".git/objects/{}/{}", &commit_hash[0..2], &commit_hash[2..]);
    let raw_data = GitObjectReader::read_object(&object_path)?;
    let commit_object = CommitParser::parse(&raw_data)?;
    let mut pow_nonce: u64 = nonse;
    loop {
        let nonce_hex = format!("{:016x}", pow_nonce);
        let commit_with_pow = PowAdder::add_pow(commit_object.clone(), &nonce_hex)?;
        let serialized_data = CommitSerializer::serialize(&commit_with_pow);
        let new_hash = HashCalculator::calculate_sha1(&serialized_data);
        if pred(&new_hash) {
            // 条件を満たしたのでコミットオブジェクトを保存
            let saved_hash = GitObjectSaver::save_commit_object(&commit_with_pow, Some(".git"))?;
            println!("保存完了: .git/objects/{}/{}", &saved_hash[0..2], &saved_hash[2..]);
            println!("使用されたnonce: {} (0x{:016x})", pow_nonce, pow_nonce);
            return Ok(saved_hash);
        }
        pow_nonce += 1;
        if pow_nonce % 100000 == 0 {
            // 進捗表示
            println!("試行回数: {}, 現在のハッシュ: {}", pow_nonce, new_hash);
        }
        if pow_nonce == u64::MAX {
            return Err(GitError::InvalidCommitObject(
                "PoW計算でu64の最大値に達しました".to_string()
            ));
        }
    }
}
