//! Finaltree computes provenance fingerprints for Git working trees
//! and binds gate command output to the exact tree under test.
//!
//! `compute_fingerprint` and `compute_fingerprint_tokens` inspect a
//! local working tree through Git and filesystem walks, capturing the
//! `HEAD` commit, tracked working-tree and index blobs, dirty states,
//! untracked files, declared generated artifacts, submodules,
//! embedded repositories, executable and non-plain file or directory
//! modes, ignored files, empty directories, special files, and nested
//! `.git` entries under a canonical `finaltree-fingerprint/1` SHA-256
//! digest. `run_and_stamp` and `verify_stamped_log` bind gate command
//! arguments, exit codes, and prefixed output lines under an
//! `evidence-digest` and name every tree difference against a merge
//! candidate.
//!
//! The command line is the usual door. [`compute_fingerprint`]
//! fingerprints a local tree, [`run_and_stamp`] runs a gate command
//! and writes a stamped log, and [`verify_stamped_log`] answers match
//! or mismatch against a candidate tree. Worked command-line examples
//! with captured output stand in the `examples` folder of the
//! repository.
//!
//! `finaltree verify` prints `match` and exits 0 when the tree is
//! unchanged:
//!
//! ```text
//! match
//! ```

pub mod errors;
pub mod fingerprint;
pub mod glob;
pub mod intparse;
pub mod jsonvalue;
pub mod render;
pub mod sha256;
pub mod stamping;

pub use errors::FinaltreeError;
pub use fingerprint::{
    compute_fingerprint, compute_fingerprint_tokens, DirModeEntry, DirtyFile, DotGitFile,
    EmbeddedEntry, FileModeEntry, Fingerprint, GeneratedFile, IgnoredFile, ModeEntry, SpecialFile,
    SubmoduleEntry, TrackedFile, UntrackedFile, FORMAT,
};
pub use stamping::{
    compare_fingerprints, read_stamped_log, run_and_stamp, run_and_stamp_tokens,
    verify_stamped_log, verify_stamped_log_tokens, StampedLog, VerificationResult, STAMP_FORMAT,
};
