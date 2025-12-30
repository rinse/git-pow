use clap::Parser;

#[derive(Parser)]
#[command(name = "git-pow")]
#[command(about = "Git Proof of Work")]
pub struct Args {
    pub commit_sha: String,

    #[arg(long, default_value = "7")]
    pub difficulty: usize,

    #[arg(long, default_value = "0")]
    pub initial_nonce: u64,
}
