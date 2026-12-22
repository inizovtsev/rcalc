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

    println!("cargo:rustc-env=GIT_HASH={}", git_hash);
    println!("cargo:rustc-env=GIT_VERSION={}", git_describe);

    // not ideal, but can fix some issues
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/heads/master");

    Some(())
}

fn add_build_time() {
    // Provide build time
    // NOTE: this time may be inaccurate since build.rs can be cached.
    // TODO: maybe use shell date command here (`date --iso-860=minutes --utc`)??
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    println!("cargo:rustc-env=BUILD_TIME={}", now.as_secs());
}

fn win_main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("common_assets/win/icon.ico");
    #[cfg(not(windows))]
    {
        res.set_windres_path("x86_64-w64-mingw32-windres");
    }
    res.compile().unwrap();
    #[cfg(windows)]
    {
        // see https://github.com/mxre/winres/issues/32#issuecomment-1304805763
        println!("cargo:rustc-link-arg-bin=rcalc-ui=resource.lib");
    }
    // Building windows binaries on mac os
    #[cfg(not(windows))]
    {
        // see https://github.com/MrTanoshii/rusty-autoclicker/issues/9#issuecomment-1308194966
        println!("cargo:rustc-link-arg=-Wl,--whole-archive");
        println!("cargo:rustc-link-arg=-Wl,-Bstatic");
        println!("cargo:rustc-link-arg-bins=-lresource");
        println!("cargo:rustc-link-arg=-Wl,--no-whole-archive");
    }
}

fn main() {
    let _ = add_git_version();
    add_build_time();

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target_os == "windows" {
        win_main()
    }
}
