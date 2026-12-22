// based on https://stackoverflow.com/questions/43753491/include-git-commit-hash-as-string-into-rust-program
fn add_git_version() -> Option<()> {
    fn run_git_cmd(args: &[&str]) -> Option<String> {
        use std::process::Command;
        let Ok(cmd_out) = Command::new("git").args(args).output() else {
            println!("cargo::warning=cannot execute git {:?}", args);
            return None;
        };
        let Ok(res) = String::from_utf8(cmd_out.stdout) else {
            println!("cargo::warning=wrong utf8 sequence");
            return None;
        };

        Some(res)
    }

    let git_describe = run_git_cmd(&["describe", "--always"])?;
    let git_hash = run_git_cmd(&["rev-parse", "HEAD"])?;
    let git_commit_date = run_git_cmd(&["show", "-s", "--format=\"%ci\"", "HEAD"])?;

    println!("cargo:rustc-env=GIT_HASH={}", git_hash);
    println!("cargo:rustc-env=GIT_VERSION={}", git_describe);
    println!("cargo:rustc-env=GIT_COMMIT_DATE={}", git_commit_date);

    // not ideal, but can fix some issues
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/heads/master");

    Some(())
}

fn main() {
    let _ = add_git_version();
}
