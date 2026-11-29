//! Cross-platform portability, crate-root re-exports, and GIT_* env isolation pins.

mod common;

use std::process::Command;

use common::{make_factory_repo, write_file, Scratch};
use finaltree::jsonvalue::JsonValue;
use finaltree::{
    compute_fingerprint, DirModeEntry, DotGitFile, FileModeEntry, ModeEntry, SpecialFile,
};

#[test]
fn crate_root_reexports_all_fingerprint_member_types() {
    let dir_mode = DirModeEntry {
        path: JsonValue::text("sub"),
        mode: JsonValue::text("500"),
    };
    let dot_git = DotGitFile {
        path: JsonValue::text("sub/.git"),
        blob: JsonValue::text("00"),
    };
    let file_mode = FileModeEntry {
        path: JsonValue::text("a.txt"),
        mode: JsonValue::text("400"),
    };
    let mode = ModeEntry {
        path: JsonValue::text("run.sh"),
        mode: JsonValue::text("100755"),
    };
    let special = SpecialFile {
        path: JsonValue::text("pipe"),
        kind: JsonValue::text("fifo"),
    };
    assert_eq!(dir_mode.path, JsonValue::text("sub"));
    assert_eq!(dot_git.path, JsonValue::text("sub/.git"));
    assert_eq!(file_mode.path, JsonValue::text("a.txt"));
    assert_eq!(mode.path, JsonValue::text("run.sh"));
    assert_eq!(special.path, JsonValue::text("pipe"));
}

#[test]
fn ambient_git_env_variables_do_not_corrupt_or_spoof_fingerprints() {
    let scratch = Scratch::new("portability", "git-env");
    let real_repo = scratch.0.join("real");
    let decoy_repo = scratch.0.join("decoy");
    let plain_dir = scratch.0.join("plain");

    make_factory_repo(&real_repo);
    make_factory_repo(&decoy_repo);
    write_file(&decoy_repo, "decoy_only.txt", "decoy\n");
    common::git(&decoy_repo, &["add", "."]);
    common::git(&decoy_repo, &["commit", "-q", "-m", "decoy commit"]);
    std::fs::create_dir_all(&plain_dir).expect("plain directory stands");

    let expected = compute_fingerprint(&real_repo, &[]).expect("clean fingerprint computes");

    // 1. A plain non-repo directory must still be refused even when GIT_DIR and GIT_WORK_TREE
    //    point at a valid Git repository in the caller's environment.
    let spoofed = Command::new(env!("CARGO_BIN_EXE_finaltree"))
        .arg("fingerprint")
        .arg(&plain_dir)
        .env("GIT_DIR", decoy_repo.join(".git"))
        .env("GIT_WORK_TREE", &plain_dir)
        .env("GIT_INDEX_FILE", decoy_repo.join(".git").join("index"))
        .output()
        .expect("finaltree runs");
    assert_eq!(
        spoofed.status.code(),
        Some(2),
        "ambient GIT_DIR/GIT_WORK_TREE must not spoof a non-repository directory"
    );
    assert!(
        String::from_utf8_lossy(&spoofed.stderr).contains("is not a git working tree"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&spoofed.stderr)
    );

    // 2. A real repository must compute its own exact digest even when GIT_DIR, GIT_WORK_TREE,
    //    and GIT_INDEX_FILE point at a different repository in the caller's environment.
    let polluted = Command::new(env!("CARGO_BIN_EXE_finaltree"))
        .arg("fingerprint")
        .arg(&real_repo)
        .env("GIT_DIR", decoy_repo.join(".git"))
        .env("GIT_WORK_TREE", &decoy_repo)
        .env("GIT_INDEX_FILE", decoy_repo.join(".git").join("index"))
        .output()
        .expect("finaltree runs");
    assert_eq!(
        polluted.status.code(),
        Some(0),
        "ambient GIT_* variables must be scrubbed before child git calls: {}",
        String::from_utf8_lossy(&polluted.stderr)
    );
    let stdout = String::from_utf8(polluted.stdout).expect("fingerprint prints UTF-8");
    assert!(
        stdout.contains(&format!("\"digest\": \"{}\"", expected.digest())),
        "polluted env changed digest; stdout was:\n{stdout}"
    );
}

#[cfg(unix)]
#[test]
fn unix_directory_with_literal_backslash_is_not_reported_empty() {
    let scratch = Scratch::new("portability", "unix-backslash-dir");
    let repo = scratch.0.join("repo");
    make_factory_repo(&repo);
    let backslash_dir = repo.join("a\\b");
    std::fs::create_dir_all(&backslash_dir).expect("literal backslash directory stands");
    std::fs::write(backslash_dir.join("f.txt"), "nonempty\n").expect("child file writes");

    let fp = compute_fingerprint(&repo, &[]).expect("fingerprint computes");
    assert!(
        fp.empty_dirs.is_empty(),
        "non-empty directory with literal backslash must not appear in empty_dirs: {:?}",
        fp.empty_dirs
    );
}
