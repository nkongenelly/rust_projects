use assert_cmd::Command;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Output;
use tempfile::tempdir;

// Helpers
fn create_files(base: &Path, files: &[&str]) -> std::io::Result<()> {
    for f in files {
        let p = base.join(f);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)?;
        }
        File::create(&p)?.write_all(b"dummy\n")?;
    }
    Ok(())
}

/// Run the compiled binary with the given directory, optional date filter, and stdin input.
fn run_binary(dir: &Path, stdin_input: &str, date_filter: Option<&str>) -> Output {
    let mut cmd = Command::cargo_bin("count_idat").expect("binary built");
    cmd.write_stdin(format!(
        "{}\n{}\n{}\n",
        dir.display(),
        date_filter.unwrap_or(""),
        stdin_input
    ));
    cmd.output().expect("failed to run binary")
}

fn assert_stdout_contains(output: &Output, substr: &str) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(substr),
        "expected stdout to contain '{}' but stdout is: {:?}",
        substr,
        stdout
    );
}

// Tests
#[test]
#[track_caller]
// #[ignore]
fn test_write_stdin_four_and_missing_rows() {
    let dir = tempdir().unwrap();
    let base = dir.path();

    let files = vec![
        "proj/sampleA_001_R01C01_Grn.idat",
        "proj/sampleA_001_R02C01_Grn.idat",
        "proj/sampleA_001_R04C01_Grn.idat",
        "proj2/sampleB_002_R01C01_Grn.idat",
        "proj2/sampleB_002_R03C01_Grn.idat",
    ];

    create_files(base, &files).expect("failed to create test files");

    // supply 4 as samples per chip
    let output = run_binary(base, "4", None);
    // let stdout = String::from_utf8_lossy(&output.stdout);
    // println!("=== CHILD STDOUT ===\n{}", stdout);

    assert_stdout_contains(
        &output,
        "No date filters passed. All folders in directory will be checked.",
    );
    assert_stdout_contains(
        &output,
        &format!(
            "Chip '001 in {}/proj' missing the following samples:\n[\"R03C01\"]\n",
            base.display()
        ),
    );
    assert_stdout_contains(
        &output,
        &format!(
            "Chip '002 in {}/proj2' missing the following samples:\n[\"R02C01\", \"R04C01\"]\n",
            base.display()
        ),
    );
}

#[test]
#[track_caller]
// #[ignore]
fn test_filter_date_includes_files_when_using_start_date() {
    let dir = tempdir().unwrap();
    let base = dir.path();

    let files = vec![
        "proj/sampleC-003_R01C01_Grn.idat",
        "proj/sampleC-003_R02C01_Grn.idat",
        "proj/sampleC-003_R04C01_Grn.idat",
    ];

    create_files(base, &files).expect("failed to create test files");

    // derive start date from the first created file so filter will include it
    let any_path = base.join(files[0]);
    let sec = std::fs::metadata(&any_path)
        .and_then(|m| m.created())
        .expect("failed to read created time");
    let created_dt: chrono::DateTime<chrono::offset::Utc> = sec.into();
    let start_date = created_dt.date_naive().format("%y%m%d").to_string();

    let output = run_binary(base, "4", Some(&start_date));

    assert_stdout_contains(
        &output,
        &format!(
            "Chip 'sampleC-003 in {}/proj' missing the following samples:\n[\"R03C01\"]\n",
            base.display()
        ),
    );
}

#[test]
#[track_caller]
// #[ignore]
fn test_no_files_when_using_start_date() {
    // create a fresh temp dir with a couple of idat files
    let dir = tempdir().unwrap();
    let base = dir.path();

    let files = vec![
        "proj/sampleD 003_R01C01_Grn.idat",
        "proj/sampleD 003_R01C01_Red.idat",
    ];

    create_files(base, &files).expect("failed to create test files");

    let output = run_binary(base, "1", Some("260425-260426"));

    assert_stdout_contains(&output, "Expect 1 samples (2 total idat files) per chip.\n");
    assert_stdout_contains(
        &output,
        &format!(
            "No idat file found in given directory \"{}/proj\" within date filter \"260425\"-\"260426\"",
            base.display()
        ),
    );
    assert_stdout_contains(
        &output,
        &format!(
            "The idat files in given directory \"{}\" do not match the date filter Some(2026-04-25)-Some(2026-04-26)",
            base.display()
        ),
    );
}
