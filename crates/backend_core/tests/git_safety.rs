//! STEP-10 git safety regressions: scoped staging, isolated index, HEAD-branch pull/push,
//! safe checkout, and nested project roots.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use git2::{Repository, Signature, Status};
use tempfile::TempDir;

use backend_core::{DocumentedCommitInput, GitAuthRequest, Severity, TrackerError, TrackerStorage};

fn init_tracker(root: &Path) -> TrackerStorage {
    let storage = TrackerStorage::init(root, "GitSafety", "01_core_engine", "Core Engine")
        .expect("should init tracker");
    storage
        .create_scope(
            Some("01_core_engine"),
            "backend_core",
            "crates/backend_core",
            vec!["rust".to_string()],
            None,
        )
        .expect("should create scope");
    storage
}

fn init_repo(path: &Path) -> Repository {
    let repo = Repository::init(path).expect("should init repo");
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "Safety Tester").unwrap();
        cfg.set_str("user.email", "safety@nebulous.local").unwrap();
    }
    repo
}

/// Commits the given repo-relative paths with plain git2 (simulating the user's own `git commit`).
fn user_commit(repo: &Repository, paths: &[&str], message: &str) {
    let mut idx = repo.index().unwrap();
    idx.read(true).unwrap();
    for p in paths {
        idx.add_path(Path::new(p)).unwrap();
    }
    idx.write().unwrap();
    let tree = repo.find_tree(idx.write_tree().unwrap()).unwrap();
    let sig = Signature::now("Safety Tester", "safety@nebulous.local").unwrap();
    let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
        .unwrap();
}

fn head_branch(repo: &Repository) -> String {
    repo.head().unwrap().shorthand().unwrap().to_string()
}

fn all_refs(repo: &Repository) -> BTreeMap<String, String> {
    repo.references()
        .unwrap()
        .filter_map(|r| r.ok())
        .filter_map(|r| {
            let name = r.name().ok()?.to_string();
            let target = r
                .target()
                .map(|o| o.to_string())
                .or_else(|| r.symbolic_target().ok().flatten().map(str::to_string))?;
            Some((name, target))
        })
        .collect()
}

struct RemotePair {
    _ws1_dir: TempDir,
    _bare_dir: TempDir,
    ws2_dir: TempDir,
    storage1: TrackerStorage,
    storage2: TrackerStorage,
    repo2: Repository,
    branch: String,
}

/// Workspace 1 with a pushed `.tracker/` containing BUG-0001, and workspace 2 cloned from the
/// bare remote and checked out on the same (configured) branch.
fn setup_remote_pair() -> RemotePair {
    let ws1_dir = TempDir::new().unwrap();
    let storage1 = init_tracker(ws1_dir.path());
    let repo1 = init_repo(ws1_dir.path());
    storage1
        .create_bug(
            "Shared bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Medium,
            None,
        )
        .unwrap();
    storage1
        .git_commit_tracker(Some("chore: initial tracker"))
        .unwrap()
        .expect("initial tracker commit");
    let branch = head_branch(&repo1);

    let bare_dir = TempDir::new().unwrap();
    Repository::init_bare(bare_dir.path()).unwrap();
    repo1
        .remote("origin", bare_dir.path().to_str().unwrap())
        .unwrap();
    let mut project = storage1.read_project().unwrap();
    project.git.remote = "origin".to_string();
    project.git.branch = branch.clone();
    storage1.write_project(&project).unwrap();
    storage1
        .git_commit_tracker(Some("chore: configure remote"))
        .unwrap();
    storage1
        .git_push(&GitAuthRequest::default())
        .expect("initial push");

    let ws2_dir = TempDir::new().unwrap();
    let repo2 = Repository::clone(bare_dir.path().to_str().unwrap(), ws2_dir.path()).unwrap();
    {
        let mut cfg = repo2.config().unwrap();
        cfg.set_str("user.name", "Clone Tester").unwrap();
        cfg.set_str("user.email", "clone@nebulous.local").unwrap();
        let head_commit = repo2.head().unwrap().peel_to_commit().unwrap();
        let _ = repo2.branch(&branch, &head_commit, true);
        repo2.set_head(&format!("refs/heads/{branch}")).unwrap();
    }
    let storage2 = TrackerStorage::new(ws2_dir.path());

    RemotePair {
        _ws1_dir: ws1_dir,
        _bare_dir: bare_dir,
        ws2_dir,
        storage1,
        storage2,
        repo2,
        branch,
    }
}

fn bug_desc_rel() -> &'static str {
    ".tracker/phases/01_core_engine/domains/backend_core/items/BUG-0001/desc.md"
}

#[test]
fn pre_staged_hunk_survives_git_commit_documented() {
    let dir = TempDir::new().unwrap();
    let storage = init_tracker(dir.path());
    let repo = init_repo(dir.path());

    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/lib.rs"), "pub fn a() {}\n").unwrap();
    user_commit(&repo, &["src/lib.rs"], "initial lib");
    storage.git_commit_tracker(Some("chore: tracker")).unwrap();

    // User stages a hunk in src/lib.rs, then keeps editing the worktree.
    fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn a() {}\npub fn staged() {}\n",
    )
    .unwrap();
    {
        let mut idx = repo.index().unwrap();
        idx.read(true).unwrap();
        idx.add_path(Path::new("src/lib.rs")).unwrap();
        idx.write().unwrap();
    }
    fs::write(
        dir.path().join("src/lib.rs"),
        "pub fn a() {}\npub fn staged() {}\npub fn unstaged() {}\n",
    )
    .unwrap();
    let staged_id = {
        let mut idx = repo.index().unwrap();
        idx.read(true).unwrap();
        idx.get_path(Path::new("src/lib.rs"), 0).unwrap().id
    };
    let head_lib_id = repo
        .head()
        .unwrap()
        .peel_to_tree()
        .unwrap()
        .get_path(Path::new("src/lib.rs"))
        .unwrap()
        .id();

    storage
        .create_bug(
            "Tracker change",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    let outcome = storage
        .git_commit_documented(DocumentedCommitInput::tracker_only("record new bug"))
        .expect("tracker-only commit should succeed");
    assert!(outcome
        .changed_files
        .iter()
        .all(|p| p.starts_with(".tracker/")));

    // The commit did not include the staged hunk...
    let head_tree = repo.head().unwrap().peel_to_tree().unwrap();
    assert_eq!(
        head_tree.get_path(Path::new("src/lib.rs")).unwrap().id(),
        head_lib_id
    );
    // ...and the user's staged entry is byte-identical.
    let mut idx = repo.index().unwrap();
    idx.read(true).unwrap();
    assert_eq!(
        idx.get_path(Path::new("src/lib.rs"), 0).unwrap().id,
        staged_id
    );
    let st = repo.status_file(Path::new("src/lib.rs")).unwrap();
    assert!(st.contains(Status::INDEX_MODIFIED) && st.contains(Status::WT_MODIFIED));
    // Committed `.tracker/` paths are refreshed in the index (no phantom staged reversions).
    assert!(!storage.git_status().unwrap().tracker_dirty);
}

#[test]
fn workspace_commits_require_explicit_non_glob_paths_and_skip_untracked() {
    let dir = TempDir::new().unwrap();
    let storage = init_tracker(dir.path());
    let repo = init_repo(dir.path());
    storage
        .create_bug(
            "Bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    storage.git_commit_tracker(None).unwrap();

    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/fix.rs"), "pub fn fix() {}\n").unwrap();
    fs::write(dir.path().join("secret.env"), "TOKEN=hunter2\n").unwrap();

    // Default input is tracker-only.
    assert!(DocumentedCommitInput::default().tracker_only);
    let parsed: DocumentedCommitInput =
        serde_json::from_str(r#"{"summary":"x"}"#).expect("deserializes");
    assert!(parsed.tracker_only);

    let glob_err = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Glob paths must be rejected")
                .with_paths(["src/*.rs"]),
        )
        .expect_err("glob path rejected");
    assert!(matches!(glob_err, TrackerError::ValidationError(ref m) if m.contains("glob")));

    let abs_err = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Absolute paths must be rejected")
                .with_paths(["/etc/passwd"]),
        )
        .expect_err("absolute path rejected");
    assert!(matches!(abs_err, TrackerError::ValidationError(_)));

    let no_paths_err = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Workspace commit without paths")
                .with_tracker_only(false),
        )
        .expect_err("workspace commit without paths rejected");
    assert!(matches!(no_paths_err, TrackerError::ValidationError(ref m) if m.contains("paths")));

    // Listing a directory stages tracked changes only; listing the file stages it.
    let outcome = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Add explicit fix module")
                .with_paths(["src/fix.rs"]),
        )
        .expect("explicit path commit");
    assert!(outcome.changed_files.contains(&"src/fix.rs".to_string()));
    let head_tree = repo.head().unwrap().peel_to_tree().unwrap();
    assert!(head_tree.get_path(Path::new("secret.env")).is_err());
    assert_eq!(
        storage.git_status().unwrap().dirty_workspace_files,
        vec!["secret.env".to_string()]
    );
}

#[test]
fn pull_and_push_on_non_configured_branch_error_and_leave_refs_unchanged() {
    let pair = setup_remote_pair();

    // Remote advances so a pull would have something to fast-forward.
    pair.storage1
        .create_bug(
            "Upstream bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    pair.storage1.git_commit_tracker(None).unwrap();
    pair.storage1.git_push(&GitAuthRequest::default()).unwrap();

    // Workspace 2 switches to a feature branch.
    let head_commit = pair.repo2.head().unwrap().peel_to_commit().unwrap();
    pair.repo2.branch("feature", &head_commit, false).unwrap();
    pair.repo2.set_head("refs/heads/feature").unwrap();

    let refs_before = all_refs(&pair.repo2);
    let fetch_head = pair.repo2.path().join("FETCH_HEAD");
    let fetch_head_before = fs::read(&fetch_head).ok();

    let err = pair
        .storage2
        .git_pull(&GitAuthRequest::default())
        .expect_err("pull on non-configured branch must fail");
    assert!(
        matches!(err, TrackerError::GitError(ref m) if m.contains("feature") && m.contains(&pair.branch)),
        "error should name both branches: {err:?}"
    );
    let push_err = pair
        .storage2
        .git_push(&GitAuthRequest::default())
        .expect_err("push on non-configured branch must fail");
    assert!(matches!(push_err, TrackerError::GitError(ref m) if m.contains("feature")));

    assert_eq!(all_refs(&pair.repo2), refs_before);
    assert_eq!(fs::read(&fetch_head).ok(), fetch_head_before);
    assert_eq!(head_branch(&pair.repo2), "feature");
    assert!(pair.storage2.load_item_detail_by_id("BUG-0002").is_err());
}

#[test]
fn dirty_tracker_edit_survives_merge_attempt() {
    let pair = setup_remote_pair();
    let desc_rel = bug_desc_rel();

    // Remote edits BUG-0001's desc.md.
    let ws1_desc = pair.storage1.project_root().join(desc_rel);
    let mut remote_text = fs::read_to_string(&ws1_desc).unwrap();
    remote_text.push_str("\nRemote note.\n");
    fs::write(&ws1_desc, &remote_text).unwrap();
    pair.storage1
        .git_commit_tracker(Some("docs: remote note"))
        .unwrap()
        .expect("remote commit");
    pair.storage1.git_push(&GitAuthRequest::default()).unwrap();

    // Workspace 2 diverges with an unrelated commit (forces the normal-merge path)...
    fs::write(pair.ws2_dir.path().join("README.md"), "# ws2\n").unwrap();
    user_commit(&pair.repo2, &["README.md"], "docs: readme");
    // ...and has an uncommitted edit to the same tracker file.
    let ws2_desc = pair.ws2_dir.path().join(desc_rel);
    let local_text = format!(
        "{}\nLocal uncommitted note.\n",
        fs::read_to_string(&ws2_desc).unwrap()
    );
    fs::write(&ws2_desc, &local_text).unwrap();

    let head_before = pair.repo2.head().unwrap().target().unwrap();
    let err = pair
        .storage2
        .git_pull(&GitAuthRequest::default())
        .expect_err("pull must refuse to overwrite dirty .tracker edit");
    assert!(matches!(err, TrackerError::GitError(ref m) if m.contains("desc.md")));
    assert_eq!(fs::read_to_string(&ws2_desc).unwrap(), local_text);
    assert_eq!(pair.repo2.head().unwrap().target().unwrap(), head_before);
}

#[test]
fn nested_project_root_commit_stages_tracker() {
    let repo_dir = TempDir::new().unwrap();
    let repo = init_repo(repo_dir.path());
    let nested = repo_dir.path().join("apps/service");
    fs::create_dir_all(&nested).unwrap();
    let storage = init_tracker(&nested);
    storage
        .create_bug(
            "Nested bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();

    let sha = storage
        .git_commit_tracker(Some("chore: nested tracker"))
        .unwrap();
    assert!(sha.is_some(), "nested .tracker must be committed");
    let head_tree = repo.head().unwrap().peel_to_tree().unwrap();
    assert!(head_tree
        .get_path(Path::new("apps/service/.tracker/project.toml"))
        .is_ok());
    assert!(!storage.git_status().unwrap().tracker_dirty);

    // Documented commit with a project-relative workspace path lands at the nested repo path.
    fs::create_dir_all(nested.join("src")).unwrap();
    fs::write(nested.join("src/main.rs"), "fn main() {}\n").unwrap();
    let outcome = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Add nested service entrypoint")
                .with_paths(["src/main.rs"]),
        )
        .expect("nested documented commit");
    assert!(outcome.documentation_updated);
    let head_tree = repo.head().unwrap().peel_to_tree().unwrap();
    assert!(head_tree
        .get_path(Path::new("apps/service/src/main.rs"))
        .is_ok());
    assert!(head_tree
        .get_path(Path::new(
            "apps/service/.tracker/phases/01_core_engine/domains/backend_core/items/BUG-0001/item.toml"
        ))
        .is_ok());
    let status = storage.git_status().unwrap();
    assert!(
        !status.tracker_dirty && !status.workspace_dirty,
        "{status:?}"
    );
}

#[test]
fn git_sync_aborts_before_push_when_pull_reports_duplicate_ids() {
    let pair = setup_remote_pair();

    // Workspace 1 adds a second scope and duplicates BUG-0001 into it, then pushes to the bare remote.
    pair.storage1
        .create_scope(
            Some("01_core_engine"),
            "cli_surface",
            "crates/cli_surface",
            vec!["rust".to_string()],
            None,
        )
        .unwrap();
    let src_bug_dir = pair
        .storage1
        .project_root()
        .join(".tracker/phases/01_core_engine/domains/backend_core/items/BUG-0001");
    let dup_bug_dir = pair
        .storage1
        .project_root()
        .join(".tracker/phases/01_core_engine/domains/cli_surface/items/BUG-0001");
    fs::create_dir_all(&dup_bug_dir).unwrap();
    fs::copy(src_bug_dir.join("item.toml"), dup_bug_dir.join("item.toml")).unwrap();
    fs::copy(src_bug_dir.join("desc.md"), dup_bug_dir.join("desc.md")).unwrap();
    pair.storage1
        .git_commit_tracker(Some("chore: introduce duplicate BUG-0001"))
        .unwrap()
        .expect("remote duplicate commit");
    pair.storage1
        .git_push(&GitAuthRequest::default())
        .expect("push duplicate to bare remote");

    let bare_repo = Repository::open(pair._bare_dir.path()).unwrap();
    let remote_ref_name = format!("refs/heads/{}", pair.branch);
    let remote_oid_before = bare_repo
        .find_reference(&remote_ref_name)
        .unwrap()
        .target()
        .unwrap();

    // Workspace 2 creates a local commit that must NOT be pushed once pull reports duplicate_ids.
    fs::write(pair.ws2_dir.path().join("LOCAL.md"), "local work\n").unwrap();
    user_commit(&pair.repo2, &["LOCAL.md"], "docs: local commit in ws2");

    let err = pair
        .storage2
        .git_sync_with_report(None, &GitAuthRequest::default())
        .expect_err("git_sync_with_report must abort before push when pull reports duplicate_ids");
    assert!(
        matches!(err, TrackerError::GitError(ref msg) if msg.to_lowercase().contains("duplicate") && msg.contains("BUG-0001")),
        "expected GitError mentioning duplicate and BUG-0001, got {err:?}"
    );

    let remote_oid_after = bare_repo
        .find_reference(&remote_ref_name)
        .unwrap()
        .target()
        .unwrap();
    assert_eq!(
        remote_oid_after, remote_oid_before,
        "remote ref must not be updated with local commits when duplicate IDs are detected"
    );
}

#[test]
fn git_commit_documented_records_reachable_fix_sha_and_stat_clean_index() {
    let dir = TempDir::new().unwrap();
    let storage = init_tracker(dir.path());
    let repo = init_repo(dir.path());
    storage
        .create_bug(
            "Reachable fix sha bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Medium,
            None,
        )
        .unwrap();
    storage
        .git_commit_tracker(Some("chore: initial tracker"))
        .unwrap()
        .expect("initial tracker commit");

    fs::create_dir_all(dir.path().join("src")).unwrap();
    let fix_path = dir.path().join("src/fix.rs");
    fs::write(&fix_path, "pub fn reachable_fix() -> bool { true }\n").unwrap();

    let outcome = storage
        .git_commit_documented(
            DocumentedCommitInput::for_item("BUG-0001", "Record reachable fix sha in history")
                .with_paths(["src/fix.rs"]),
        )
        .expect("documented commit should succeed");
    assert!(outcome.documentation_updated);

    let head = repo.head().unwrap().peel_to_commit().unwrap();
    let parent = head.parent(0).unwrap();
    assert_ne!(head.id(), parent.id());

    let resolved = repo
        .revparse_single(&outcome.recorded_fix_sha)
        .expect("recorded_fix_sha must resolve in repository")
        .peel_to_commit()
        .unwrap();
    assert_eq!(
        resolved.id(),
        parent.id(),
        "recorded_fix_sha must be reachable as HEAD~1"
    );
    assert_eq!(parent.message().unwrap().trim(), outcome.message.trim());

    let head_tree = head.tree().unwrap();
    assert!(head_tree.get_path(Path::new("src/fix.rs")).is_ok());
    let item_entry = head_tree
        .get_path(Path::new(
            ".tracker/phases/01_core_engine/domains/backend_core/items/BUG-0001/item.toml",
        ))
        .expect("item.toml in HEAD tree");
    let item_blob = repo.find_blob(item_entry.id()).unwrap();
    assert!(
        std::str::from_utf8(item_blob.content())
            .unwrap()
            .contains(&outcome.recorded_fix_sha),
        "HEAD item.toml must contain recorded_fix_sha"
    );
    let desc_entry = head_tree
        .get_path(Path::new(
            ".tracker/phases/01_core_engine/domains/backend_core/items/BUG-0001/desc.md",
        ))
        .expect("desc.md in HEAD tree");
    let desc_blob = repo.find_blob(desc_entry.id()).unwrap();
    assert!(
        std::str::from_utf8(desc_blob.content())
            .unwrap()
            .contains(&outcome.recorded_fix_sha),
        "HEAD desc.md must contain recorded_fix_sha"
    );

    let mut idx = repo.index().unwrap();
    idx.read(true).unwrap();
    let idx_entry = idx
        .get_path(Path::new("src/fix.rs"), 0)
        .expect("index entry for committed workspace file");
    let disk_meta = fs::symlink_metadata(&fix_path).unwrap();
    assert_ne!(
        idx_entry.mtime.seconds(),
        0,
        "index entry mtime must be populated from disk metadata"
    );
    assert_eq!(idx_entry.file_size, disk_meta.len() as u32);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(idx_entry.mtime.seconds(), disk_meta.mtime() as i32);
        assert_eq!(idx_entry.ino, disk_meta.ino() as u32);
    }
}

#[test]
fn pull_propagates_merge_reconcile_error_without_advancing_head() {
    let pair = setup_remote_pair();

    // Workspace 1 creates a feature (updates derived indexes) and pushes to origin.
    pair.storage1
        .create_feature(
            "Remote feature",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    pair.storage1
        .git_commit_tracker(Some("feat: remote feature"))
        .unwrap()
        .expect("remote feature commit");
    pair.storage1
        .git_push(&GitAuthRequest::default())
        .expect("push remote feature");

    // Workspace 2 creates a bug (divergent derived index change) and corrupts project.toml
    // so merge resolves derived index conflicts using `our` and reconcile_indexes() fails.
    pair.storage2
        .create_bug(
            "Local bug",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    fs::write(
        pair.ws2_dir.path().join(".tracker/project.toml"),
        "this is = [corrupt toml",
    )
    .unwrap();
    pair.storage2
        .git_commit_tracker(Some("chore: local task with corrupt project.toml"))
        .unwrap()
        .expect("local divergent commit");

    let head_before = pair.repo2.head().unwrap().target().unwrap();
    let err = backend_core::git_sync::pull_repo_with_auth(
        pair.ws2_dir.path(),
        "origin",
        &pair.branch,
        backend_core::git_sync::GitAuthMaterial::default(),
    )
    .expect_err("pull_repo_with_auth must propagate reconcile_indexes error");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error from failed reconcile"
    );
    assert_eq!(
        pair.repo2.head().unwrap().target().unwrap(),
        head_before,
        "HEAD must remain at pre-pull commit when reconcile_indexes fails"
    );
    let remote_feat_dir = pair
        .ws2_dir
        .path()
        .join(".tracker/phases/01_core_engine/domains/backend_core/items/FEAT-0001");
    assert!(
        !remote_feat_dir.exists(),
        "working tree must be clean of remote feature files (FEAT-0001) after failed pull"
    );
}

#[test]
fn pull_rolls_back_workdir_when_merge_reconcile_fails() {
    let pair = setup_remote_pair();

    // Workspace 1 adds FEAT-0001 and a remote workspace file, then pushes to origin.
    pair.storage1
        .create_feature(
            "Remote feature for rollback",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    let repo1 = Repository::open(pair.storage1.project_root()).unwrap();
    let remote_file_rel = "remote_docs/guide.md";
    let ws1_remote_file = pair.storage1.project_root().join(remote_file_rel);
    fs::create_dir_all(ws1_remote_file.parent().unwrap()).unwrap();
    fs::write(&ws1_remote_file, "# Remote guide\n").unwrap();
    user_commit(&repo1, &[remote_file_rel], "docs: add remote guide");
    pair.storage1
        .git_commit_tracker(Some("feat: remote feature for rollback"))
        .unwrap()
        .expect("remote feature commit");
    pair.storage1
        .git_push(&GitAuthRequest::default())
        .expect("push remote changes");

    // Workspace 2 creates a local divergent bug, commits a corrupt .tracker/project.toml,
    // and keeps an unrelated untracked NOTES.tmp file.
    let project_toml_path = pair.ws2_dir.path().join(".tracker/project.toml");
    let valid_project_toml = fs::read_to_string(&project_toml_path).unwrap();
    pair.storage2
        .create_bug(
            "Local bug for rollback",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    fs::write(&project_toml_path, "this is = [corrupt toml").unwrap();
    pair.storage2
        .git_commit_tracker(Some("chore: local bug with corrupt project.toml"))
        .unwrap()
        .expect("local divergent commit");

    let notes_path = pair.ws2_dir.path().join("NOTES.tmp");
    fs::write(&notes_path, "untracked local notes\n").unwrap();

    let head_before = pair.repo2.head().unwrap().target().unwrap();
    let err = backend_core::git_sync::pull_repo_with_auth(
        pair.ws2_dir.path(),
        "origin",
        &pair.branch,
        backend_core::git_sync::GitAuthMaterial::default(),
    )
    .expect_err("pull_repo_with_auth must fail when reconcile_indexes fails");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error from failed reconcile"
    );

    assert_eq!(
        pair.repo2.head().unwrap().target().unwrap(),
        head_before,
        "HEAD must remain unchanged after failed pull"
    );
    let remote_feat_dir = pair
        .ws2_dir
        .path()
        .join(".tracker/phases/01_core_engine/domains/backend_core/items/FEAT-0001");
    let ws2_remote_file = pair.ws2_dir.path().join(remote_file_rel);
    assert!(
        !remote_feat_dir.exists(),
        "FEAT-0001 directory must be removed from disk on rollback"
    );
    assert!(
        !ws2_remote_file.exists(),
        "remote workspace file must be removed from disk on rollback"
    );
    assert!(
        !ws2_remote_file.parent().unwrap().exists(),
        "newly emptied parent directory created by remote file must be pruned on rollback"
    );
    assert_eq!(
        fs::read_to_string(&notes_path).unwrap(),
        "untracked local notes\n",
        "pre-existing untracked NOTES.tmp must be preserved on rollback"
    );

    // Restoring valid .tracker/project.toml and committing allows a subsequent pull to succeed.
    fs::write(&project_toml_path, &valid_project_toml).unwrap();
    pair.storage2
        .git_commit_tracker(Some("fix: restore valid project.toml"))
        .unwrap()
        .expect("restore project.toml commit");

    let pulled = backend_core::git_sync::pull_repo_with_auth(
        pair.ws2_dir.path(),
        "origin",
        &pair.branch,
        backend_core::git_sync::GitAuthMaterial::default(),
    )
    .expect("subsequent pull_repo_with_auth must succeed cleanly after fixing project.toml");
    assert!(pulled, "subsequent pull should merge remote changes");
    assert!(
        remote_feat_dir.join("item.toml").exists(),
        "FEAT-0001 should exist after subsequent successful pull"
    );
    assert!(
        ws2_remote_file.exists(),
        "remote workspace file should exist after subsequent successful pull"
    );
    assert_eq!(
        fs::read_to_string(&notes_path).unwrap(),
        "untracked local notes\n",
        "NOTES.tmp must remain intact after subsequent successful pull"
    );
}

#[test]
fn pull_rollback_preserves_unrelated_unstaged_tracked_edits() {
    let pair = setup_remote_pair();
    let repo1 = Repository::open(pair.storage1.project_root()).unwrap();

    // Commit a tracked README.md in workspace 1, push, and pull into workspace 2 so both
    // workspaces share it as a committed tracked file.
    let ws1_readme = pair.storage1.project_root().join("README.md");
    fs::write(&ws1_readme, "# Project\ninitial content\n").unwrap();
    user_commit(&repo1, &["README.md"], "docs: add README");
    pair.storage1
        .git_push(&GitAuthRequest::default())
        .expect("push README");
    let synced = backend_core::git_sync::pull_repo_with_auth(
        pair.ws2_dir.path(),
        "origin",
        &pair.branch,
        backend_core::git_sync::GitAuthMaterial::default(),
    )
    .expect("pull README into workspace 2");
    assert!(
        synced,
        "workspace 2 should fast-forward to include README.md"
    );

    // Workspace 1 adds FEAT-0001 and an unrelated remote file (not touching README.md) and pushes.
    pair.storage1
        .create_feature(
            "Remote feature for scoped rollback",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    let remote_file_rel = "remote_docs/guide.md";
    let ws1_remote_file = pair.storage1.project_root().join(remote_file_rel);
    fs::create_dir_all(ws1_remote_file.parent().unwrap()).unwrap();
    fs::write(&ws1_remote_file, "# Remote guide\n").unwrap();
    user_commit(&repo1, &[remote_file_rel], "docs: add remote guide");
    pair.storage1
        .git_commit_tracker(Some("feat: remote feature for scoped rollback"))
        .unwrap()
        .expect("remote feature commit");
    pair.storage1
        .git_push(&GitAuthRequest::default())
        .expect("push remote changes");

    // Workspace 2 creates a local divergent bug and commits a corrupt .tracker/project.toml so
    // the 3-way merge fails during post-checkout reconcile_indexes.
    let project_toml_path = pair.ws2_dir.path().join(".tracker/project.toml");
    pair.storage2
        .create_bug(
            "Local bug for scoped rollback",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Low,
            None,
        )
        .unwrap();
    fs::write(&project_toml_path, "this is = [corrupt toml").unwrap();
    pair.storage2
        .git_commit_tracker(Some("chore: local bug with corrupt project.toml"))
        .unwrap()
        .expect("local divergent commit");

    // Make an unrelated unstaged local edit to the tracked README.md in workspace 2.
    let ws2_readme = pair.ws2_dir.path().join("README.md");
    let local_edit = "# Project\ninitial content\nuncommitted local edit\n";
    fs::write(&ws2_readme, local_edit).unwrap();

    let head_before = pair.repo2.head().unwrap().target().unwrap();
    let err = backend_core::git_sync::pull_repo_with_auth(
        pair.ws2_dir.path(),
        "origin",
        &pair.branch,
        backend_core::git_sync::GitAuthMaterial::default(),
    )
    .expect_err("pull_repo_with_auth must fail when reconcile_indexes fails");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error from failed reconcile"
    );

    assert_eq!(
        pair.repo2.head().unwrap().target().unwrap(),
        head_before,
        "HEAD must remain unchanged after failed pull"
    );
    let remote_feat_dir = pair
        .ws2_dir
        .path()
        .join(".tracker/phases/01_core_engine/domains/backend_core/items/FEAT-0001");
    let ws2_remote_file = pair.ws2_dir.path().join(remote_file_rel);
    assert!(
        !remote_feat_dir.exists(),
        "FEAT-0001 directory must be removed from disk on rollback"
    );
    assert!(
        !ws2_remote_file.exists(),
        "remote workspace file must be removed from disk on rollback"
    );
    assert!(
        !ws2_remote_file.parent().unwrap().exists(),
        "newly emptied parent directory created by remote file must be pruned on rollback"
    );
    assert_eq!(
        fs::read_to_string(&ws2_readme).unwrap(),
        local_edit,
        "unrelated unstaged local edit to tracked README.md must be preserved on rollback"
    );
}

#[test]
fn fetch_repo_with_auth_does_not_double_retry_auth_failure() {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock HTTP listener");
    let addr = listener.local_addr().expect("listener addr");
    listener
        .set_nonblocking(true)
        .expect("set listener nonblocking");

    let request_count = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let count_bg = Arc::clone(&request_count);
    let stop_bg = Arc::clone(&stop);

    let server = std::thread::spawn(move || {
        while !stop_bg.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
                    let mut buf = [0u8; 2048];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    if n > 0 {
                        count_bg.fetch_add(1, Ordering::SeqCst);
                        let resp = "HTTP/1.1 401 Unauthorized\r\n\
                                    WWW-Authenticate: Basic realm=\"test\"\r\n\
                                    Content-Length: 0\r\n\
                                    Connection: close\r\n\r\n";
                        let _ = stream.write_all(resp.as_bytes());
                        let _ = stream.flush();
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let dir = TempDir::new().expect("tempdir");
    let repo = init_repo(dir.path());
    fs::write(dir.path().join("README.md"), "# test\n").expect("write README");
    user_commit(&repo, &["README.md"], "initial");
    let branch = head_branch(&repo);
    repo.remote("origin", &format!("http://{addr}/repo.git"))
        .expect("add origin");

    let auth = backend_core::git_sync::GitAuthMaterial {
        pat: Some("test-pat-value".to_string().into()),
        ..Default::default()
    };
    let result = backend_core::git_sync::fetch_repo_with_auth(dir.path(), "origin", &branch, auth);

    stop.store(true, Ordering::SeqCst);
    let _ = TcpStream::connect(addr);
    server.join().expect("join mock HTTP server");

    assert!(
        result.is_err(),
        "fetch_repo_with_auth must fail on 401 Unauthorized"
    );
    let observed = request_count.load(Ordering::SeqCst);
    assert_eq!(
        observed, 1,
        "fetch_repo_with_auth must send exactly 1 HTTP request and not double-retry auth failure (got {observed})"
    );
}

#[test]
fn git_commit_documented_rolls_back_doc_edit_when_ref_update_fails() {
    let dir = TempDir::new().expect("tempdir");
    let storage = init_tracker(dir.path());
    let repo = init_repo(dir.path());

    let mut project = storage.read_project().expect("read project");
    project.git.commit_policy.auto_append_to_desc = true;
    storage.write_project(&project).expect("write project");

    storage
        .create_bug(
            "Rollback doc edit on ref failure",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Medium,
            None,
        )
        .expect("create bug");
    storage
        .git_commit_tracker(Some("chore: initial tracker"))
        .expect("initial tracker commit");

    fs::create_dir_all(dir.path().join("src")).expect("create src dir");
    fs::write(dir.path().join("src/fix.rs"), "pub fn fix() {}\n").expect("write fix.rs");

    let head_before = repo
        .head()
        .expect("HEAD")
        .peel_to_commit()
        .expect("head commit")
        .id();
    let (_, detail_before) = storage
        .load_item_detail_by_id("BUG-0001")
        .expect("load bug before");
    let desc_before = fs::read_to_string(dir.path().join(bug_desc_rel())).expect("read desc.md");

    let head_ref = repo.find_reference("HEAD").expect("HEAD ref");
    let symbolic_ref = head_ref
        .symbolic_target()
        .expect("symbolic target")
        .expect("HEAD should be symbolic")
        .to_string();
    let lock_path = repo.path().join(format!("{symbolic_ref}.lock"));
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent).expect("create lock parent dir");
    }
    fs::write(&lock_path, "locked").expect("create ref lockfile");

    let result = storage.git_commit_documented(
        DocumentedCommitInput::for_item("BUG-0001", "Attempt documented fix")
            .with_paths(["src/fix.rs"]),
    );
    assert!(
        result.is_err(),
        "git_commit_documented must fail when branch ref lockfile blocks update"
    );

    let head_after = repo
        .head()
        .expect("HEAD")
        .peel_to_commit()
        .expect("head commit")
        .id();
    assert_eq!(head_after, head_before, "HEAD must remain unchanged");

    let (_, detail_after) = storage
        .load_item_detail_by_id("BUG-0001")
        .expect("load bug after");
    assert_eq!(
        detail_after.manifest.history.previous_fixes, detail_before.manifest.history.previous_fixes,
        "item.toml history.previous_fixes must match pre-call snapshot"
    );
    assert_eq!(
        detail_after.description_markdown, detail_before.description_markdown,
        "item description_markdown must match pre-call snapshot"
    );
    let desc_after = fs::read_to_string(dir.path().join(bug_desc_rel())).expect("read desc.md");
    assert_eq!(
        desc_after, desc_before,
        "desc.md on disk must match pre-call snapshot"
    );
}
