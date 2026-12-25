//! `usage lint --docs` checks the commands a CLI's Markdown shows against its spec.

use std::path::{Path, PathBuf};
use std::process::Output;

const SPEC: &str = r#"name "t"
bin "t"
about "x"
unknown_flags "error"
cmd "run" help="run" {
    flag "--fast" help="fast"
}
"#;

/// A directory for one test, removed when it ends.
struct Dir(PathBuf);

impl Dir {
    fn new(case: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("usage_lint_docs_{case}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lint(dir: &Path, args: &[&str]) -> Output {
    lint_spec(SPEC, dir, args)
}

fn lint_spec(spec: &str, dir: &Path, args: &[&str]) -> Output {
    assert_cmd::Command::new(assert_cmd::cargo::cargo_bin!("usage"))
        .current_dir(dir)
        .arg("lint")
        .args(args)
        .arg("-")
        .write_stdin(spec)
        .output()
        .unwrap()
}

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_flag_the_cli_does_not_have_fails_with_its_page_and_line() {
    let dir = Dir::new("finding");
    write(
        dir.path(),
        "docs/guide.md",
        "# Guide\n\n```sh\nt run --fast\nt run --quick\n```\n",
    );
    let output = lint(dir.path(), &["--docs", "docs"]);
    assert_eq!(output.status.code(), Some(1));
    let page = Path::new("docs").join("guide.md");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().next(),
        Some(
            format!(
                "error [unknown-doc-flag] at {}:5: `t run` has no flag --quick, shown as `t run --quick`",
                page.display()
            )
            .as_str()
        )
    );
    // the docs are only read when asked for
    assert!(lint(dir.path(), &[]).status.success());
}

#[test]
fn a_marked_command_is_skipped() {
    let dir = Dir::new("skip");
    write(
        dir.path(),
        "README.md",
        "`t run --fast`, once `t run --quick`<!-- cli: skip -->\n\n\
         <!-- cli: skip -->\n```sh\nt run --quick\n```\n",
    );
    let output = lint(dir.path(), &["--docs", "README.md"]);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_directory_is_searched_without_dependencies_or_site_output() {
    let dir = Dir::new("search");
    write(dir.path(), "docs/b/two.mdx", "`t nope`\n");
    write(dir.path(), "docs/a.md", "`t missing`\n");
    write(dir.path(), "docs/node_modules/x/README.md", "`t other`\n");
    write(dir.path(), "docs/.vitepress/x.md", "`t other`\n");
    write(dir.path(), "docs/notes.txt", "`t other`\n");
    // not a page, whatever its name
    #[cfg(unix)]
    let _socket = std::os::unix::net::UnixListener::bind(dir.path().join("docs/s.md")).unwrap();
    let output = lint(dir.path(), &["--docs", "docs", "--format", "json"]);
    let issues: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let messages: Vec<&str> = issues
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["message"].as_str().unwrap())
        .collect();
    assert_eq!(
        messages,
        [
            "`t` has no command `missing`, shown as `t missing`",
            "`t` has no command `nope`, shown as `t nope`"
        ]
    );
}

/// A misspelled path or a spec under another name would otherwise pass forever.
#[test]
fn docs_with_nothing_to_check_fail() {
    let dir = Dir::new("nothing");
    write(dir.path(), "README.md", "`other run`\n");
    let output = lint(dir.path(), &["--docs", "README.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("no-doc-commands"));

    let output = lint(dir.path(), &["--docs", "missing"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("No docs at missing"));
}

/// This repository's own docs show `usage` commands, so they are held to the same check.
#[test]
fn usage_docs_show_commands_usage_has() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = assert_cmd::Command::new(assert_cmd::cargo::cargo_bin!("usage"))
        .current_dir(root)
        .args(["lint", "cli/usage.usage.kdl", "--format", "json"])
        .args(["--docs", "docs", "--docs", "README.md", "--docs", "skills"])
        .output()
        .unwrap();
    let issues: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    let wrong: Vec<String> = issues
        .iter()
        .filter(|issue| issue["code"].as_str().unwrap().contains("-doc-"))
        .map(|issue| format!("{}: {}", issue["location"], issue["message"]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The view is already a finding, so it does not end the run without a report.
#[test]
fn a_view_that_cannot_be_built_keeps_the_other_findings() {
    let dir = Dir::new("view");
    std::fs::write(dir.path().join("README.md"), "`t run --slow`\n").unwrap();
    let spec = format!("{SPEC}view \"bad\" root=\"missing\"\n");
    let output = lint_spec(
        &spec,
        dir.path(),
        &["--format", "json", "--docs", "README.md"],
    );
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("invalid-view"), "{stdout}");
    assert!(stdout.contains("unknown-doc-flag"), "{stdout}");
}
