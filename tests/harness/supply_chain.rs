//! Supply chain (spec/build-invariants.md, ADR 2026-10-06-rust-build-zero-dependencies, ADR 2026-10-14-supply-chain-pinned-actions): no crates,
//! every GitHub Action pinned to a full commit SHA, no `-latest` runners,
//! Dependabot watching every npm lockfile (ADR 2026-11-06-dependabot-nu-checker),
//! and Dependabot PRs merged only after every CI job (ADR 2026-12-26-dependabot-merge-job).

use std::path::Path;

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn cargo_lock_lists_only_this_package() {
    let lock = std::fs::read_to_string(repo().join("Cargo.lock")).unwrap();
    let packages = lock.lines().filter(|l| l.trim() == "[[package]]").count();
    assert_eq!(
        packages, 1,
        "Cargo.lock lists a dependency; ADR 2026-10-06-rust-build-zero-dependencies needs a new ADR first"
    );
}

#[test]
fn actions_are_pinned_to_commit_shas() {
    let mut unpinned = Vec::new();
    let dir = repo().join(".github/workflows");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim_start().trim_start_matches("- ");
            let Some(spec) = line.strip_prefix("uses:") else {
                continue;
            };
            let spec = spec.split('#').next().unwrap().trim();
            // Local actions (./path) live in this repository.
            if spec.starts_with("./") {
                continue;
            }
            let sha = spec.rsplit_once('@').map(|(_, r)| r).unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                unpinned.push(format!("{}:{}: {spec}", file.display(), n + 1));
            }
        }
    }
    assert!(
        unpinned.is_empty(),
        "pin these actions to a full commit SHA, with the version in a comment:\n{}",
        unpinned.join("\n")
    );
}

#[test]
fn runners_name_an_os_release() {
    let mut moving = Vec::new();
    let dir = repo().join(".github/workflows");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            if let Some(label) = line.trim_start().strip_prefix("runs-on:") {
                if label.trim().ends_with("-latest") {
                    moving.push(format!("{}:{}: {}", file.display(), n + 1, label.trim()));
                }
            }
        }
    }
    assert!(
        moving.is_empty(),
        "name an OS release (e.g. ubuntu-24.04), not a -latest label:\n{}",
        moving.join("\n")
    );
}

#[test]
fn dependabot_watches_every_npm_lockfile() {
    // Each CI-only npm tool lives in scripts/<tool>/ with its own lockfile.
    // Dependabot only proposes bumps for the directories its config lists, so
    // a tool added without an entry would silently age.
    let config = std::fs::read_to_string(repo().join(".github/dependabot.yml")).unwrap();
    let npm_dirs: Vec<&str> = config
        .split("- package-ecosystem:")
        .skip(1)
        .filter(|entry| entry.split_whitespace().next() == Some("npm"))
        .filter_map(|entry| entry.lines().find_map(|l| l.trim().strip_prefix("directory:")))
        .map(str::trim)
        .collect();
    let mut tools: Vec<_> = std::fs::read_dir(repo().join("scripts"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("package-lock.json").is_file())
        .collect();
    tools.sort();
    assert!(!tools.is_empty(), "expected npm tools under scripts/");
    let missing: Vec<String> = tools
        .iter()
        .map(|p| format!("/scripts/{}", p.file_name().unwrap().to_str().unwrap()))
        .filter(|dir| !npm_dirs.contains(&dir.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "add an npm entry to .github/dependabot.yml for:\n{}",
        missing.join("\n")
    );
}

#[test]
fn dependabot_merge_waits_for_every_ci_job() {
    // The merge job lands Dependabot PRs on its own, so it must wait for
    // every check in CI, including any added later.
    let ci = std::fs::read_to_string(repo().join(".github/workflows/ci.yml")).unwrap();
    let jobs_text = ci.split_once("\njobs:\n").expect("ci.yml has jobs").1;
    let jobs: Vec<&str> = jobs_text
        .lines()
        .map(|l| l.split('#').next().unwrap().trim_end())
        .filter(|l| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        .map(|l| l.trim().trim_end_matches(':'))
        .collect();
    // The job's own lines: everything indented under `  dependabot-merge:`.
    let merge: Vec<&str> = jobs_text
        .split("\n  dependabot-merge:\n")
        .nth(1)
        .expect("ci.yml has a dependabot-merge job")
        .lines()
        .take_while(|l| l.is_empty() || l.starts_with("   "))
        .collect();
    let merge = merge.join("\n");
    let needs: Vec<&str> = merge
        .lines()
        .find_map(|l| l.trim().strip_prefix("needs: ["))
        .expect("dependabot-merge lists its needs as [a, b]")
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .collect();
    let missing: Vec<&str> = jobs
        .iter()
        .copied()
        .filter(|j| *j != "dependabot-merge" && !needs.contains(j))
        .collect();
    assert!(
        missing.is_empty(),
        "dependabot-merge must need every other CI job; add: {}",
        missing.join(", ")
    );
    // The whole guard, so loosening any part of it (always() for success(),
    // `||` for `&&`, dropping the author or repository check) fails here.
    let mut lines = merge.lines().skip_while(|l| !l.starts_with("    if:"));
    let first = lines.next().expect("dependabot-merge has a job-level if");
    let first = first.trim_start().trim_start_matches("if:").trim();
    let guard = if first == ">-" {
        lines
            .take_while(|l| l.starts_with("      "))
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        first.to_string()
    };
    assert_eq!(
        guard,
        "success() && github.event_name == 'pull_request' \
         && github.event.pull_request.user.login == 'dependabot[bot]' \
         && github.event.pull_request.head.repo.full_name == github.repository",
        "dependabot-merge must run only after every job passed, on PRs Dependabot opened in this repository"
    );
}
