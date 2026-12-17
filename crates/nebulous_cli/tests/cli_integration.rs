use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use backend_core::{ItemStatus, Severity, TrackerStorage};
use git2::{Repository, Signature};
use serde_json::Value;
use tempfile::TempDir;

fn neb_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_neb"))
}

fn seed_dogfood_tracker(root: &Path) -> TrackerStorage {
    let storage = TrackerStorage::init(
        root,
        "Nebulous",
        "01_core_engine",
        "Core Engine & Persistence",
    )
    .expect("should initialize dogfood fixture tracker");

    for (scope_id, target) in [
        ("backend_core", "crates/backend_core"),
        ("nebulous_cli", "crates/nebulous_cli"),
        ("cosmic_interface", "crates/cosmic_interface"),
    ] {
        storage
            .create_scope(
                Some("01_core_engine"),
                scope_id,
                target,
                vec!["rust".to_string()],
                Some(format!("{scope_id} domain scope")),
            )
            .expect("should create scope in 01_core_engine");
    }

    storage
        .create_phase("02_git_and_polish", "Git Sync & Polish", false)
        .expect("should create phase 02_git_and_polish");

    for (scope_id, target) in [
        ("backend_core", "crates/backend_core"),
        ("nebulous_cli", "crates/nebulous_cli"),
        ("cosmic_interface", "crates/cosmic_interface"),
    ] {
        storage
            .create_scope(
                Some("02_git_and_polish"),
                scope_id,
                target,
                vec!["rust".to_string()],
                Some(format!("{scope_id} domain scope")),
            )
            .expect("should create scope in 02_git_and_polish");
    }

    storage
        .create_bug(
            "Empty array fails deserialization in scope.toml",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::High,
            Some("Occurs when bugs = [] or features = [] is omitted."),
        )
        .unwrap();
    storage
        .close_item(
            "BUG-0001",
            "Added #[serde(default)] on ScopeItems vectors",
            Some("1234abc"),
            false,
        )
        .unwrap();

    storage
        .create_feature(
            "4-tier .tracker/ TOML + Markdown storage engine",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::High,
            Some("Implement atomic writes and lazy loading of desc.md."),
        )
        .unwrap();
    storage
        .close_item(
            "FEAT-0001",
            "Implemented TrackerStorage and atomic persistence",
            Some("2345bcd"),
            false,
        )
        .unwrap();

    storage
        .create_feature(
            "Workflow state machine & recurrence ledger",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::High,
            Some("Track recurrence_count and previous_fixes on close/reopen."),
        )
        .unwrap();

    storage
        .create_feature(
            "Metrics & valuation engine",
            Some("01_core_engine"),
            Some("backend_core"),
            Severity::Medium,
            Some("Compute target-days valuation, stagnation, and hotspot rankings."),
        )
        .unwrap();

    storage
        .create_feature(
            "Companion CLI (`neb`) with 16 subcommands",
            Some("01_core_engine"),
            Some("nebulous_cli"),
            Severity::Medium,
            Some("Provide human-readable and --json output modes."),
        )
        .unwrap();
    storage
        .update_item_status("FEAT-0004", ItemStatus::Pending)
        .unwrap();

    storage
        .create_feature(
            "Terminal dashboard UI (`nebulous_cli`)",
            Some("01_core_engine"),
            Some("cosmic_interface"),
            Severity::High,
            Some("4-column Kanban board, context drawer, and metrics view."),
        )
        .unwrap();

    storage
}

fn run_neb(args: &[&str], current_dir: Option<&Path>) -> Output {
    let isolated_config = TempDir::new().expect("should create isolated NEBULOUS_CONFIG_DIR");
    let mut cmd = Command::new(neb_bin());
    cmd.args(args);
    cmd.env("NEBULOUS_CONFIG_DIR", isolated_config.path());
    if let Some(dir) = current_dir {
        cmd.current_dir(dir);
    }
    cmd.output().expect("should execute neb binary")
}

fn run_neb_ok(args: &[&str], current_dir: Option<&Path>) -> String {
    let output = run_neb(args, current_dir);
    if !output.status.success() {
        panic!(
            "neb {:?} failed with status {:?}\nstdout:\n{}\nstderr:\n{}",
            args,
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8(output.stdout).expect("stdout should be valid UTF-8")
}

fn run_neb_json(args: &[&str], current_dir: Option<&Path>) -> Value {
    let mut full_args = vec!["--json"];
    full_args.extend_from_slice(args);
    let stdout = run_neb_ok(&full_args, current_dir);
    serde_json::from_str(&stdout).unwrap_or_else(|err| {
        panic!(
            "Failed to parse JSON output from neb {:?}: {err}\nRaw stdout:\n{stdout}",
            full_args
        )
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let dest_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dest_path)?;
        } else {
            fs::copy(entry.path(), dest_path)?;
        }
    }
    Ok(())
}

#[test]
fn test_temp_dir_full_cli_lifecycle_and_json_mode() {
    let temp = TempDir::new().expect("should create temp dir");
    let root_str = temp.path().to_str().unwrap();

    // 1. `neb init`
    let init_json = run_neb_json(
        &[
            "--root",
            root_str,
            "init",
            "--name",
            "CliTestProject",
            "--phase-id",
            "01_foundation",
            "--phase-title",
            "Foundation Phase",
        ],
        None,
    );
    assert_eq!(init_json["status"], "initialized");
    assert_eq!(init_json["project_name"], "CliTestProject");
    assert_eq!(init_json["active_phase"], "01_foundation");
    assert_eq!(init_json["default_scope"], "inbox");
    assert!(temp.path().join(".tracker/project.toml").is_file());

    // 2. `neb scope add` & `neb scope list`
    let scope_add_json = run_neb_json(
        &[
            "--root",
            root_str,
            "scope",
            "add",
            "backend_core",
            "--target",
            "crates/backend_core",
            "--stack",
            "rust,serde,toml",
            "--desc",
            "Core backend storage crate",
        ],
        None,
    );
    assert_eq!(scope_add_json["id"], "backend_core");
    assert_eq!(scope_add_json["target"], "crates/backend_core");

    let scope_list_json = run_neb_json(&["--root", root_str, "scope", "list"], None);
    assert_eq!(scope_list_json["phase_id"], "01_foundation");
    let scopes_arr = scope_list_json["scopes"].as_array().unwrap();
    assert_eq!(scopes_arr.len(), 2); // inbox + backend_core

    // 3. `neb bug` (explicit scope and default inbox fallback)
    let bug1_json = run_neb_json(
        &[
            "--root",
            root_str,
            "bug",
            "Empty array fails deserialization",
            "-s",
            "backend_core",
            "--severity",
            "high",
            "-d",
            "Occurs when scope.toml has bugs = []",
        ],
        None,
    );
    assert_eq!(bug1_json["id"], "BUG-0001");
    assert_eq!(bug1_json["type"], "bug");
    assert_eq!(bug1_json["severity"], "high");
    assert_eq!(bug1_json["scope_id"], "backend_core");

    // Bug with explicit `-s inbox` goes to `inbox`
    let bug2_json = run_neb_json(
        &[
            "--root",
            root_str,
            "bug",
            "Unscoped triage issue",
            "-s",
            "inbox",
        ],
        None,
    );
    assert_eq!(bug2_json["id"], "BUG-0002");
    assert_eq!(bug2_json["scope_id"], "inbox");
    assert_eq!(bug2_json["severity"], "medium");

    // 4. `neb feat`
    let feat1_json = run_neb_json(
        &[
            "--root",
            root_str,
            "feat",
            "Implement companion CLI subcommands",
            "-s",
            "backend_core",
            "--severity",
            "critical",
            "-d",
            "Support all 16 subcommands with clap derive",
        ],
        None,
    );
    assert_eq!(feat1_json["id"], "FEAT-0001");
    assert_eq!(feat1_json["type"], "feature");
    assert_eq!(feat1_json["severity"], "critical");
    assert_eq!(feat1_json["scope_id"], "backend_core");

    // 5. `neb list` (and ancestor directory discovery without `--root`)
    let nested_dir = temp.path().join("crates/backend_core/src");
    fs::create_dir_all(&nested_dir).unwrap();
    let list_from_nested = run_neb_json(&["list"], Some(&nested_dir));
    assert_eq!(list_from_nested["total"], 3);

    let list_bugs_only = run_neb_json(
        &[
            "--root",
            root_str,
            "list",
            "--type",
            "bug",
            "-s",
            "backend_core",
        ],
        None,
    );
    assert_eq!(list_bugs_only["total"], 1);
    assert_eq!(list_bugs_only["items"][0]["id"], "BUG-0001");

    // 6. `neb timer <start|status|stop>` and `neb log`
    let timer_idle = run_neb_json(&["--root", root_str, "timer", "status"], None);
    assert_eq!(timer_idle["active"], false);

    let timer_start = run_neb_json(
        &[
            "--root",
            root_str,
            "timer",
            "start",
            "BUG-0001",
            "--note",
            "Debugging serde default",
        ],
        None,
    );
    assert_eq!(timer_start["action"], "start");
    assert_eq!(timer_start["active"], true);
    assert_eq!(timer_start["item_id"], "BUG-0001");

    let timer_running = run_neb_json(&["--root", root_str, "timer", "status"], None);
    assert_eq!(timer_running["active"], true);
    assert_eq!(timer_running["item_id"], "BUG-0001");

    let timer_stop = run_neb_json(&["--root", root_str, "timer", "stop", "BUG-0001"], None);
    assert_eq!(timer_stop["action"], "stop");
    assert_eq!(timer_stop["active"], false);
    assert_eq!(timer_stop["item_id"], "BUG-0001");

    let log_json = run_neb_json(&["--root", root_str, "log", "BUG-0001", "-m", "45"], None);
    assert_eq!(log_json["id"], "BUG-0001");
    assert_eq!(log_json["added_minutes"], 45);
    assert_eq!(log_json["logged_time_minutes"], 45);

    // 7. `neb status`, `neb close`, `neb reopen`
    let status_json = run_neb_json(
        &["--root", root_str, "status", "BUG-0001", "in_progress"],
        None,
    );
    assert_eq!(status_json["status"], "in_progress");
    assert_eq!(status_json["recurrence_count"], 0);

    let close_json = run_neb_json(
        &[
            "--root",
            root_str,
            "close",
            "BUG-0001",
            "-m",
            "Added #[serde(default)] on bugs and features vecs",
            "--commit",
            "a4f89c1",
        ],
        None,
    );
    assert_eq!(close_json["status"], "closed");
    assert_eq!(close_json["previous_fixes_count"], 1);
    assert_eq!(close_json["fix"]["commit"], "a4f89c1");
    assert_eq!(
        close_json["fix"]["summary"],
        "Added #[serde(default)] on bugs and features vecs"
    );

    let reopen_json = run_neb_json(
        &[
            "--root",
            root_str,
            "reopen",
            "BUG-0001",
            "-r",
            "Still fails when [items] section is omitted entirely",
        ],
        None,
    );
    assert_eq!(reopen_json["status"], "open");
    assert_eq!(reopen_json["recurrence_count"], 1);
    assert_eq!(reopen_json["iteration_count"], 2);

    // Verify `neb list --recurring` returns BUG-0001
    let recurring_list = run_neb_json(&["--root", root_str, "list", "--recurring"], None);
    assert_eq!(recurring_list["total"], 1);
    assert_eq!(recurring_list["items"][0]["id"], "BUG-0001");
    assert_eq!(recurring_list["items"][0]["recurrence_count"], 1);

    // 8. `neb show`
    let show_json = run_neb_json(&["--root", root_str, "show", "BUG-0001"], None);
    assert_eq!(show_json["item"]["id"], "BUG-0001");
    assert_eq!(show_json["effort"]["logged_time_minutes"], 45);
    assert_eq!(show_json["history"]["recurrence_count"], 1);
    assert!(show_json["description_markdown"]
        .as_str()
        .unwrap()
        .contains("Still fails when [items] section is omitted entirely"));

    // 9. `neb context` (both full prompt and `--refs-only`)
    let refs_out = run_neb_ok(
        &["--root", root_str, "context", "BUG-0001", "--refs-only"],
        None,
    );
    assert!(refs_out.contains("@.tracker/phases/01_foundation/domains/backend_core/scope.toml"));
    assert!(refs_out
        .contains("@.tracker/phases/01_foundation/domains/backend_core/items/BUG-0001/item.toml"));
    assert!(refs_out
        .contains("@.tracker/phases/01_foundation/domains/backend_core/items/BUG-0001/desc.md"));

    let prompt_out = run_neb_ok(&["--root", root_str, "context", "BUG-0001"], None);
    assert!(prompt_out.contains("# Bounded Agent Task: BUG-0001"));
    assert!(prompt_out.contains("crates/backend_core"));
    assert!(prompt_out.contains("REGRESSION & PREVIOUS FIX WARNING (`recurrence_count = 1`)"));
    assert!(prompt_out.contains("a4f89c1"));

    // 10. `neb metrics`
    let metrics_json = run_neb_json(&["--root", root_str, "metrics"], None);
    assert_eq!(metrics_json["total_items"], 3);
    assert_eq!(metrics_json["completed_items"], 0);
    assert_eq!(metrics_json["total_logged_minutes"], 45);
    assert_eq!(metrics_json["item_hotspots"][0]["item_id"], "BUG-0001");
    assert_eq!(metrics_json["item_hotspots"][0]["recurrence_count"], 1);

    // 11. `neb phase <add|use|list>`
    let phase_add_json = run_neb_json(
        &[
            "--root",
            root_str,
            "phase",
            "add",
            "02_polish",
            "--title",
            "Polish & Release",
        ],
        None,
    );
    assert_eq!(phase_add_json["phase_id"], "02_polish");
    assert_eq!(phase_add_json["active_phase"], "01_foundation");

    let phase_use_json = run_neb_json(&["--root", root_str, "phase", "use", "02_polish"], None);
    assert_eq!(phase_use_json["active_phase"], "02_polish");

    let phase_list_json = run_neb_json(&["--root", root_str, "phase", "list"], None);
    assert_eq!(phase_list_json["active_phase"], "02_polish");
    assert_eq!(phase_list_json["phases"].as_array().unwrap().len(), 2);

    // 12. `neb sync-index` repairs manually corrupted `scope.toml`
    let storage = TrackerStorage::new(temp.path());
    let mut scope_manifest = storage.read_scope("01_foundation", "backend_core").unwrap();
    scope_manifest.items.bugs.clear();
    scope_manifest.items.features.clear();
    storage
        .write_scope("01_foundation", "backend_core", &scope_manifest)
        .unwrap();

    let sync_idx_json = run_neb_json(&["--root", root_str, "sync-index"], None);
    assert_eq!(sync_idx_json["phases_reconciled"], 2);
    assert_eq!(sync_idx_json["total_items"], 3);

    let restored_scope = storage.read_scope("01_foundation", "backend_core").unwrap();
    assert_eq!(restored_scope.items.bugs.len(), 1);
    assert_eq!(restored_scope.items.features.len(), 1);
}

#[test]
fn test_live_repository_tracker_directory_and_cloned_mutations() {
    let fixture = TempDir::new().expect("should create temp dogfood fixture dir");
    let root = fixture.path();
    let root_str = root.to_str().unwrap();

    let live_storage = seed_dogfood_tracker(root);
    let index_before = live_storage
        .load_index()
        .expect("seeded .tracker/ index should load cleanly");

    // 1. Verify read-only commands directly against the seeded `.tracker/` fixture directory
    let list_human = run_neb_ok(&["--root", root_str, "list"], None);
    assert!(list_human
        .contains("BUG-0001   bug      closed       high      01_core_engine   backend_core"));
    assert!(list_human
        .contains("FEAT-0001  feature  closed       high      01_core_engine   backend_core"));
    assert!(list_human
        .contains("FEAT-0004  feature  pending      medium    01_core_engine   nebulous_cli"));

    let list_json = run_neb_json(&["--root", root_str, "list"], None);
    assert_eq!(list_json["project_name"], "Nebulous");
    assert!(list_json["total"].as_u64().unwrap() >= 6);

    let show_out = run_neb_ok(&["--root", root_str, "show", "BUG-0001"], None);
    assert!(show_out.contains("BUG-0001"));
    assert!(show_out.contains("backend_core"));

    let context_refs = run_neb_ok(
        &["--root", root_str, "context", "FEAT-0004", "--refs-only"],
        None,
    );
    assert!(
        context_refs.contains("@.tracker/phases/01_core_engine/domains/nebulous_cli/scope.toml")
    );
    assert!(context_refs.contains(
        "@.tracker/phases/01_core_engine/domains/nebulous_cli/items/FEAT-0004/item.toml"
    ));

    let context_prompt = run_neb_ok(&["--root", root_str, "context", "BUG-0001"], None);
    assert!(context_prompt.contains("# Bounded Agent Task: BUG-0001"));
    assert!(context_prompt.contains("crates/backend_core"));

    let metrics_human = run_neb_ok(&["--root", root_str, "metrics"], None);
    assert!(metrics_human.contains("Nebulous Project Metrics & Valuation"));
    assert!(metrics_human.contains("01_core_engine"));

    let metrics_json = run_neb_json(&["--root", root_str, "metrics"], None);
    assert!(metrics_json["total_items"].as_u64().unwrap() >= 6);
    assert!(metrics_json["completed_items"].as_u64().unwrap() >= 2);

    // Verify `neb sync-index` against seeded `.tracker/` preserves the exact index state
    let sync_live_json = run_neb_json(&["--root", root_str, "sync-index"], None);
    assert_eq!(sync_live_json["phases_reconciled"], 2);
    assert_eq!(sync_live_json["scopes_reconciled"], 8);
    let index_after = live_storage.load_index().unwrap();
    assert_eq!(index_before, index_after);

    // 2. Copy the seeded `.tracker/` directory to another temporary workspace and exercise mutating
    // commands (`neb bug`, `neb feat`, `neb timer`, `neb close`, `neb reopen`, `neb sync-index`)
    let temp_live = TempDir::new().expect("should create temp copy dir");
    copy_dir_recursive(&root.join(".tracker"), &temp_live.path().join(".tracker"))
        .expect("should copy seeded .tracker/ into temp dir");
    let copy_root_str = temp_live.path().to_str().unwrap();

    let new_bug = run_neb_json(
        &[
            "--root",
            copy_root_str,
            "bug",
            "CLI table alignment edge case",
            "-s",
            "nebulous_cli",
            "--severity",
            "low",
        ],
        None,
    );
    assert_eq!(new_bug["id"], "BUG-0002");
    assert_eq!(new_bug["scope_id"], "nebulous_cli");

    let new_feat = run_neb_json(
        &[
            "--root",
            copy_root_str,
            "feat",
            "JSON output flag for all neb subcommands",
            "-s",
            "nebulous_cli",
            "--severity",
            "high",
        ],
        None,
    );
    assert_eq!(new_feat["id"], "FEAT-0006");

    run_neb_ok(
        &["--root", copy_root_str, "timer", "start", "FEAT-0004"],
        None,
    );
    run_neb_ok(&["--root", copy_root_str, "timer", "stop"], None);

    let closed_feat4 = run_neb_json(
        &[
            "--root",
            copy_root_str,
            "close",
            "FEAT-0004",
            "-m",
            "Implemented all 16 neb subcommands in crates/nebulous_cli",
            "--merged",
        ],
        None,
    );
    assert_eq!(closed_feat4["status"], "merged");

    let reopened_feat4 = run_neb_json(
        &[
            "--root",
            copy_root_str,
            "reopen",
            "FEAT-0004",
            "-r",
            "Add extra integration test assertions",
        ],
        None,
    );
    assert_eq!(reopened_feat4["status"], "open");
    assert_eq!(reopened_feat4["recurrence_count"], 1);

    let reclosed_feat4 = run_neb_json(
        &[
            "--root",
            copy_root_str,
            "close",
            "FEAT-0004",
            "-m",
            "Completed integration test coverage",
        ],
        None,
    );
    assert_eq!(reclosed_feat4["status"], string_status(ItemStatus::Closed));
    assert_eq!(reclosed_feat4["previous_fixes_count"], 2);

    let reconcile_copy = run_neb_json(&["--root", copy_root_str, "sync-index"], None);
    assert_eq!(reconcile_copy["total_items"], 8);
    assert_eq!(reconcile_copy["counters"]["bug"], 2);
    assert_eq!(reconcile_copy["counters"]["feature"], 6);
}

fn string_status(st: ItemStatus) -> String {
    st.to_string()
}

#[test]
fn test_git_sync_and_error_edge_cases() {
    let temp = TempDir::new().unwrap();
    let root_str = temp.path().to_str().unwrap();

    // Error case 1: Running `neb list` in a directory without `.tracker/`
    let missing_out = run_neb(&["--root", root_str, "list"], None);
    assert!(!missing_out.status.success());

    // Initialize git repo + `.tracker/`
    let repo = Repository::init(temp.path()).expect("should init git repo");
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "Test User").unwrap();
        cfg.set_str("user.email", "test@example.com").unwrap();
        let sig = Signature::now("Test User", "test@example.com").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
            .unwrap();
    }

    run_neb_ok(&["--root", root_str, "init", "--name", "GitTest"], None);
    run_neb_ok(
        &["--root", root_str, "bug", "Bug to commit via neb sync"],
        None,
    );

    // Error case 2: Empty title rejected
    let empty_title = run_neb(&["--root", root_str, "bug", "   "], None);
    assert!(!empty_title.status.success());

    // Error case 3: Reopening an already-open item fails
    let reopen_open = run_neb(&["--root", root_str, "reopen", "BUG-0001"], None);
    assert!(!reopen_open.status.success());

    // Error case 4: Closing with an empty summary fails
    let empty_close = run_neb(
        &["--root", root_str, "close", "BUG-0001", "-m", "   "],
        None,
    );
    assert!(!empty_close.status.success());

    // Error case 5: Stopping timer when none is active fails
    let stop_inactive = run_neb(&["--root", root_str, "timer", "stop"], None);
    assert!(!stop_inactive.status.success());

    // Error case 6: Starting a second timer while one is active fails
    run_neb_ok(&["--root", root_str, "timer", "start", "BUG-0001"], None);
    let double_start = run_neb(&["--root", root_str, "timer", "start", "BUG-0001"], None);
    assert!(!double_start.status.success());

    // Error case 7: Stopping timer with mismatched item ID fails
    let mismatch_stop = run_neb(&["--root", root_str, "timer", "stop", "BUG-9999"], None);
    assert!(!mismatch_stop.status.success());
    run_neb_ok(&["--root", root_str, "timer", "stop", "BUG-0001"], None);

    // `neb sync` commits dirty `.tracker/` files into the Git repository
    let sync_json = run_neb_json(
        &[
            "--root",
            root_str,
            "sync",
            "-m",
            "chore(tracker): snapshot BUG-0001",
        ],
        None,
    );
    assert!(sync_json["committed_or_head_sha"].as_str().is_some());
    assert_eq!(sync_json["tracker_dirty_after"], false);
}

fn run_neb_with_env(args: &[&str], current_dir: Option<&Path>, config_dir: &Path) -> Output {
    let mut cmd = Command::new(neb_bin());
    cmd.args(args);
    cmd.env("NEBULOUS_CONFIG_DIR", config_dir);
    if let Some(dir) = current_dir {
        cmd.current_dir(dir);
    }
    cmd.output().expect("should execute neb binary")
}

fn run_neb_json_with_env(args: &[&str], current_dir: Option<&Path>, config_dir: &Path) -> Value {
    let mut full_args = vec!["--json"];
    full_args.extend_from_slice(args);
    let output = run_neb_with_env(&full_args, current_dir, config_dir);
    if !output.status.success() {
        panic!(
            "neb {:?} failed with status {:?}\nstdout:\n{}\nstderr:\n{}",
            full_args,
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stdout = String::from_utf8(output.stdout).expect("stdout should be valid UTF-8");
    serde_json::from_str(&stdout).unwrap_or_else(|err| {
        panic!(
            "Failed to parse JSON output from neb {:?}: {err}\nRaw stdout:\n{stdout}",
            full_args
        )
    })
}

#[test]
fn test_project_registry_ingest_component_pin_rollback_and_git_commit() {
    let temp = TempDir::new().expect("should create temp dir");
    let cfg_dir = temp.path().join("nebulous_config");
    let proj_alpha = temp.path().join("orbit_alpha");
    let proj_beta = temp.path().join("neb_beta");
    fs::create_dir_all(&proj_alpha).unwrap();
    fs::create_dir_all(&proj_beta).unwrap();

    // Initialize Git repository in proj_alpha
    let repo = Repository::init(&proj_alpha).expect("should init git repo");
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "Orbit Bot").unwrap();
        cfg.set_str("user.email", "bot@example.com").unwrap();
        let sig = Signature::now("Orbit Bot", "bot@example.com").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
            .unwrap();
    }

    // Create sample multi-ecosystem directories in proj_alpha
    fs::create_dir_all(proj_alpha.join("crates/core_lib/src")).unwrap();
    fs::write(
        proj_alpha.join("crates/core_lib/Cargo.toml"),
        "[package]\nname = \"core_lib\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        proj_alpha.join("crates/core_lib/src/lib.rs"),
        "pub fn boot() -> bool { true }\n",
    )
    .unwrap();

    fs::create_dir_all(proj_alpha.join("iso")).unwrap();
    fs::write(
        proj_alpha.join("iso/build.sh"),
        "#!/usr/bin/env bash\necho 'Building Orbit ISO'\n",
    )
    .unwrap();

    let alpha_str = proj_alpha.to_str().unwrap();
    let beta_str = proj_beta.to_str().unwrap();

    // 1. `neb project add | list | switch | remove`
    let add_alpha = run_neb_json_with_env(
        &[
            "project",
            "add",
            alpha_str,
            "--name",
            "Orbit Alpha",
            "--tag",
            "distro,sid,custom",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(add_alpha["action"], "add");
    assert_eq!(add_alpha["id"], "orbit_alpha");
    assert_eq!(add_alpha["name"], "Orbit Alpha");
    assert_eq!(add_alpha["active_project_id"], "orbit_alpha");

    let add_beta = run_neb_json_with_env(
        &["project", "add", beta_str, "--name", "Neb Beta"],
        None,
        &cfg_dir,
    );
    assert_eq!(add_beta["id"], "neb_beta");
    assert_eq!(add_beta["active_project_id"], "neb_beta");

    let list_projects = run_neb_json_with_env(&["project", "list"], None, &cfg_dir);
    assert_eq!(list_projects["total"], 2);
    assert_eq!(list_projects["active_project_id"], "neb_beta");

    let switch_alpha = run_neb_json_with_env(&["project", "switch", "Orbit Alpha"], None, &cfg_dir);
    assert_eq!(switch_alpha["action"], "switch");
    assert_eq!(switch_alpha["active_project_id"], "orbit_alpha");

    let remove_beta = run_neb_json_with_env(&["project", "remove", "neb_beta"], None, &cfg_dir);
    assert_eq!(remove_beta["action"], "remove");
    assert_eq!(remove_beta["id"], "neb_beta");
    assert_eq!(remove_beta["active_project_id"], "orbit_alpha");

    // 2. `neb ingest --write-manifests --promote-all`
    let ingest_json = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "ingest",
            "--write-manifests",
            "--promote-all",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(ingest_json["total_components"], 2);
    assert_eq!(ingest_json["promoted_scopes"].as_array().unwrap().len(), 2);
    assert!(proj_alpha
        .join("crates/core_lib/nebulous.component.toml")
        .is_file());
    assert!(proj_alpha.join("iso/nebulous.component.toml").is_file());

    // 3. `neb component list | show | init | pin | rollback`
    let comp_list =
        run_neb_json_with_env(&["--root", alpha_str, "component", "list"], None, &cfg_dir);
    assert_eq!(comp_list["total"], 2);

    let comp_init = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "component",
            "init",
            "iso",
            "--id",
            "iso",
            "--name",
            "Orbit Live ISO",
            "--type",
            "os_image",
            "--flag",
            "--custom-lto,--zstd",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(comp_init["id"], "iso");
    assert_eq!(comp_init["component_type"], "os_image");

    // Pin stable release with dependency versions
    let comp_pin = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "component",
            "pin",
            "iso",
            "--commit",
            "good123",
            "--script",
            "iso/build.sh",
            "--dep",
            "linux-custom=6.12.4-1,systemd=256.8-1",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(comp_pin["action"], "pin");
    assert_eq!(comp_pin["last_known_good"]["commit_sha"], "good123");
    assert_eq!(
        comp_pin["last_known_good"]["dependency_pins"]["linux-custom"],
        "6.12.4-1"
    );

    let comp_show = run_neb_json_with_env(
        &["--root", alpha_str, "component", "show", "iso"],
        None,
        &cfg_dir,
    );
    assert_eq!(comp_show["pinned_release"]["commit_sha"], "good123");

    // Create an active bug on `iso` scope and simulate a broken rolling update, then rollback
    let bug_json = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "bug",
            "Boot failure after Kernel 6.13-rc1 bump",
            "-s",
            "iso",
            "--severity",
            "critical",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(bug_json["id"], "BUG-0001");

    // Verify `neb context --copy` gracefully falls back on headless CI without failing
    let ctx_copy = run_neb_json_with_env(
        &["--root", alpha_str, "context", "BUG-0001", "--copy"],
        None,
        &cfg_dir,
    );
    assert_eq!(ctx_copy["item_id"], "BUG-0001");
    assert!(ctx_copy["output"]
        .as_str()
        .unwrap()
        .contains("Bounded Agent Task: BUG-0001"));

    // Mutate dependency version on disk, then run `neb component rollback iso -i BUG-0001`
    let storage = TrackerStorage::new(&proj_alpha);
    storage
        .record_component_rolling_update(
            "iso",
            backend_core::RollingUpdateEntry {
                dependency_name: "linux-custom".to_string(),
                kind: "cargo".to_string(),
                previous_version: Some("6.12.4-1".to_string()),
                new_version: "6.13.0-rc1".to_string(),
                tracked_item_id: Some("BUG-0001".to_string()),
                status: "failed".to_string(),
                ..Default::default()
            },
        )
        .unwrap();

    let rollback_json = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "component",
            "rollback",
            "iso",
            "-i",
            "BUG-0001",
            "-r",
            "VM boot panicked in initramfs with 6.13.0-rc1",
        ],
        None,
        &cfg_dir,
    );
    assert_eq!(rollback_json["action"], "rollback");
    assert_eq!(rollback_json["restored"], true);
    assert_eq!(rollback_json["regression_recorded"], true);
    assert_eq!(rollback_json["item_id"], "BUG-0001");
    assert_eq!(rollback_json["recurrence_count"], 1);

    let restored_iso = storage.read_component_manifest("iso").unwrap();
    let custom_dep = restored_iso
        .dependencies
        .iter()
        .find(|d| d.name == "linux-custom")
        .unwrap();
    assert_eq!(custom_dep.current_version, "6.12.4-1");

    // 4. `neb git status` and `neb git commit -i <ITEM_ID> -m <SUMMARY> --path <FILES>`
    let git_status_before =
        run_neb_json_with_env(&["--root", alpha_str, "git", "status"], None, &cfg_dir);
    assert_eq!(git_status_before["workspace_dirty"], true);
    assert_eq!(git_status_before["tracker_dirty"], true);

    // Policy check: attempting to commit workspace code without `-i <ITEM_ID>` fails when require_item_id is true
    let missing_item_commit = run_neb_with_env(
        &[
            "--root",
            alpha_str,
            "git",
            "commit",
            "-m",
            "Undocumented workspace commit attempt",
            "--path",
            "iso/build.sh",
        ],
        None,
        &cfg_dir,
    );
    assert!(
        !missing_item_commit.status.success(),
        "undocumented workspace commit must be rejected by commit_policy"
    );

    // `--all` was removed: whole-repo staging is no longer possible
    let all_flag = run_neb_with_env(
        &["--root", alpha_str, "git", "commit", "-m", "x", "--all"],
        None,
        &cfg_dir,
    );
    assert!(!all_flag.status.success());

    // Documented commit with `-i BUG-0001 -m <SUMMARY> --path <FILES>` succeeds and updates item.toml + desc.md atomically
    let commit_json = run_neb_json_with_env(
        &[
            "--root",
            alpha_str,
            "git",
            "commit",
            "-i",
            "BUG-0001",
            "-m",
            "Restore Kernel 6.12.4-1 pin and stabilize ISO build script",
            "--path",
            "crates/core_lib/Cargo.toml,crates/core_lib/src/lib.rs,crates/core_lib/nebulous.component.toml,iso/build.sh,iso/nebulous.component.toml",
        ],
        None,
        &cfg_dir,
    );
    assert!(commit_json["commit_sha"].as_str().is_some());
    assert_eq!(commit_json["item_id"], "BUG-0001");
    assert_eq!(commit_json["scope_id"], "iso");
    assert_eq!(commit_json["documentation_updated"], true);
    assert!(commit_json["message"]
        .as_str()
        .unwrap()
        .starts_with("[BUG-0001](iso) Restore Kernel 6.12.4-1 pin"));

    let git_status_after =
        run_neb_json_with_env(&["--root", alpha_str, "git", "status"], None, &cfg_dir);
    assert_eq!(git_status_after["workspace_dirty"], false);
    assert_eq!(git_status_after["tracker_dirty"], false);

    let (_, detail_after) = storage.load_item_detail_by_id("BUG-0001").unwrap();
    assert_eq!(detail_after.manifest.history.previous_fixes.len(), 1);
    assert!(detail_after
        .description_markdown
        .contains("Restore Kernel 6.12.4-1 pin and stabilize ISO build script"));
}

#[test]
fn test_mcp_stdio_jsonrpc_session_end_to_end() {
    use std::io::Write;
    use std::process::Stdio;

    let temp = TempDir::new().expect("should create temp dir for MCP test");
    let cfg_dir = temp.path().join("mcp_config");
    let root = temp.path().join("orbit_workspace");
    fs::create_dir_all(&root).unwrap();

    // Initialize Git repository + files for ingestion
    let repo = Repository::init(&root).expect("should init git repo");
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "MCP Agent").unwrap();
        cfg.set_str("user.email", "agent@nebulous.dev").unwrap();
        let sig = Signature::now("MCP Agent", "agent@nebulous.dev").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
            .unwrap();
    }

    fs::create_dir_all(root.join("crates/kernel_mgr/src")).unwrap();
    fs::write(
        root.join("crates/kernel_mgr/Cargo.toml"),
        "[package]\nname = \"kernel_mgr\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        root.join("crates/kernel_mgr/src/lib.rs"),
        "pub fn verify_boot() -> bool { true }\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("iso")).unwrap();
    fs::write(
        root.join("iso/build.sh"),
        "#!/usr/bin/env bash\necho 'building iso'\n",
    )
    .unwrap();

    let storage = TrackerStorage::init(&root, "Orbit", "01_rolling_core", "Rolling Release Core")
        .expect("should init Orbit tracker");
    let _ = backend_core::register_project_in(
        &cfg_dir,
        storage.project_root(),
        Some("Orbit"),
        vec!["distro".to_string()],
        true,
    )
    .unwrap();

    // Build a sequence of JSON-RPC 2.0 requests exercising the full MCP lifecycle and all 4 tool suites
    let requests = vec![
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "test-agent", "version": "1.0.0" }
            }
        }),
        // Notification (no id) -> must not emit a response line
        serde_json::json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "ingest_project_directory",
                "arguments": {
                    "write_manifests": true,
                    "promote_all": true,
                    "dry_run": false
                }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "list_crate_boundaries",
                "arguments": {}
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "pin_stable_release",
                "arguments": {
                    "component_id": "iso",
                    "commit_sha": "stable01",
                    "build_script_path": "iso/build.sh",
                    "build_flags": ["--custom-signed", "--rootfs-zstd"],
                    "dependency_pins": {
                        "linux-custom": "6.12.4-1",
                        "live-build": "20261101"
                    }
                }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "record_rolling_update",
                "arguments": {
                    "component_id": "iso",
                    "dependency_name": "linux-custom",
                    "kind": "cargo",
                    "previous_version": "6.12.4-1",
                    "new_version": "6.13.0-rc2",
                    "upstream_source": "https://packages.example.com/kernel",
                    "build_script_path": "iso/build.sh",
                    "summary": "Bump custom kernel to 6.13.0-rc2"
                }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "get_active_task",
                "arguments": {}
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": {
                "name": "record_verification_run",
                "arguments": {
                    "component_id": "iso",
                    "passed": false,
                    "exit_code": 134,
                    "command": "virt-system-x86_64 -cdrom orbit.iso --nographic",
                    "summary": "Kernel panic mounting overlayfs in live boot",
                    "logs_excerpt": "VFS: Cannot open root device overlay"
                }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": {
                "name": "rollback_to_pinned_release",
                "arguments": {
                    "component_id": "iso",
                    "restore_manifest": true,
                    "reason": "Auto-rollback triggered after VM exit code 134",
                    "dry_run": false
                }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "git_commit_documented",
                "arguments": {
                    "item_id": "FEAT-0001",
                    "summary": "Rollback linux-custom to 6.12.4-1 after VM boot failure",
                    "dry_run": false
                }
            }
        }),
        // Edge case: unknown tool returns JSON-RPC error -32602
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "name": "nonexistent_tool",
                "arguments": {}
            }
        }),
    ];

    let mut stdin_payload = String::new();
    for req in &requests {
        stdin_payload.push_str(&serde_json::to_string(req).unwrap());
        stdin_payload.push('\n');
    }

    let mut child = Command::new(neb_bin())
        .args(["--root", root.to_str().unwrap(), "mcp"])
        .env("NEBULOUS_CONFIG_DIR", &cfg_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("should spawn neb mcp subprocess");

    {
        let child_stdin = child.stdin.as_mut().expect("stdin should be piped");
        child_stdin
            .write_all(stdin_payload.as_bytes())
            .expect("should write JSON-RPC lines to neb mcp stdin");
    }

    let output = child
        .wait_with_output()
        .expect("neb mcp should exit cleanly when stdin closes");
    assert!(
        output.status.success(),
        "neb mcp failed:\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout_str = String::from_utf8(output.stdout).expect("valid UTF-8 stdout");
    let responses: Vec<Value> = stdout_str
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).expect("each line must be valid JSON-RPC"))
        .collect();

    // 11 requests with `id` (the notification had no `id` and emitted no response)
    assert_eq!(responses.len(), 11);

    // 1. initialize
    assert_eq!(responses[0]["id"], 1);
    assert_eq!(responses[0]["result"]["serverInfo"]["name"], "nebulous-mcp");

    // 2. tools/list
    assert_eq!(responses[1]["id"], 2);
    let tool_names: Vec<&str> = responses[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for expected_tool in [
        "get_active_task",
        "list_items",
        "get_item_context",
        "list_crate_boundaries",
        "create_item",
        "update_item_status",
        "close_item_with_fix",
        "record_regression",
        "list_projects",
        "switch_project",
        "list_stages",
        "set_active_stage",
        "move_item_stage",
        "ingest_project_directory",
        "upsert_component_manifest",
        "promote_component_to_scope",
        "record_rolling_update",
        "record_verification_run",
        "pin_stable_release",
        "rollback_to_pinned_release",
        "git_status",
        "git_fetch",
        "git_pull",
        "git_push",
        "git_commit_documented",
        "git_sync",
    ] {
        assert!(
            tool_names.contains(&expected_tool),
            "tools/list missing expected tool '{expected_tool}'"
        );
    }

    // 3. ingest_project_directory
    assert_eq!(responses[2]["id"], 3);
    assert_eq!(responses[2]["result"]["isError"], false);
    assert_eq!(
        responses[2]["result"]["structuredContent"]["total_components"],
        2
    );
    let mut result_keys: Vec<&str> = responses[2]["result"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    result_keys.sort_unstable();
    assert_eq!(result_keys, ["content", "isError", "structuredContent"]);

    // 4. list_crate_boundaries
    assert_eq!(responses[3]["id"], 4);
    let boundaries = responses[3]["result"]["structuredContent"]["boundaries"]
        .as_array()
        .unwrap();
    assert!(boundaries.iter().any(|b| b["scope_id"] == "iso"));
    assert!(boundaries.iter().any(|b| b["scope_id"] == "kernel_mgr"));

    // 5. pin_stable_release
    assert_eq!(responses[4]["id"], 5);
    assert_eq!(
        responses[4]["result"]["structuredContent"]["last_known_good"]["commit_sha"],
        "stable01"
    );
    assert_eq!(
        responses[4]["result"]["structuredContent"]["last_known_good"]["dependency_pins"]
            ["linux-custom"],
        "6.12.4-1"
    );

    // 6. record_rolling_update -> auto-created tracking item FEAT-0001
    assert_eq!(responses[5]["id"], 6);
    assert_eq!(
        responses[5]["result"]["structuredContent"]["tracked_item_id"],
        "FEAT-0001"
    );
    assert_eq!(
        responses[5]["result"]["structuredContent"]["rolling_update"]["new_version"],
        "6.13.0-rc2"
    );

    // 7. get_active_task -> returns FEAT-0001 with Bounded Agent Prompt
    assert_eq!(responses[6]["id"], 7);
    assert_eq!(responses[6]["result"]["structuredContent"]["active"], true);
    assert_eq!(
        responses[6]["result"]["structuredContent"]["item_id"],
        "FEAT-0001"
    );
    assert_eq!(
        responses[6]["result"]["structuredContent"]["scope_id"],
        "iso"
    );
    assert!(
        responses[6]["result"]["structuredContent"]["bounded_prompt"]
            .as_str()
            .unwrap()
            .contains("Bounded Agent Task: FEAT-0001")
    );

    // 8. record_verification_run -> records failure on iso and FEAT-0001
    assert_eq!(responses[7]["id"], 8);
    assert_eq!(responses[7]["result"]["structuredContent"]["passed"], false);
    assert_eq!(
        responses[7]["result"]["structuredContent"]["exit_code"],
        134
    );
    assert_eq!(
        responses[7]["result"]["structuredContent"]["tracked_item_id"],
        "FEAT-0001"
    );

    // 9. rollback_to_pinned_release -> restores 6.12.4-1 and records regression on FEAT-0001
    assert_eq!(responses[8]["id"], 9);
    assert_eq!(
        responses[8]["result"]["structuredContent"]["restored"],
        true
    );
    assert_eq!(
        responses[8]["result"]["structuredContent"]["regression_recorded"],
        true
    );
    assert_eq!(
        responses[8]["result"]["structuredContent"]["item_id"],
        "FEAT-0001"
    );
    assert_eq!(
        responses[8]["result"]["structuredContent"]["recurrence_count"],
        1
    );
    assert_eq!(
        responses[8]["result"]["structuredContent"]["last_known_good"]["commit_sha"],
        "stable01"
    );

    // 10. git_commit_documented -> commits workspace + .tracker/ and updates FEAT-0001
    assert_eq!(responses[9]["id"], 10);
    assert_eq!(responses[9]["result"]["isError"], false);
    assert_eq!(
        responses[9]["result"]["structuredContent"]["item_id"],
        "FEAT-0001"
    );
    assert_eq!(
        responses[9]["result"]["structuredContent"]["documentation_updated"],
        true
    );

    // 11. unknown tool -> JSON-RPC error -32602
    assert_eq!(responses[10]["id"], 11);
    assert_eq!(responses[10]["error"]["code"], -32602);
}

#[test]
fn test_mcp_remaining_tools_resources_content_length_and_error_paths() {
    use backend_core::McpServer;
    use std::io::Cursor;

    let temp = TempDir::new().expect("should create temp dir");
    let cfg_dir = temp.path().join("mcp_cfg");
    let proj_one = temp.path().join("proj_one");
    let proj_two = temp.path().join("proj_two");
    fs::create_dir_all(&proj_one).unwrap();
    fs::create_dir_all(&proj_two).unwrap();

    let s1 = TrackerStorage::init(&proj_one, "ProjOne", "01_core", "Core Phase").unwrap();
    let s2 = TrackerStorage::init(&proj_two, "ProjTwo", "01_core", "Core Phase").unwrap();
    backend_core::register_project_in(&cfg_dir, s1.project_root(), Some("ProjOne"), vec![], true)
        .unwrap();
    backend_core::register_project_in(&cfg_dir, s2.project_root(), Some("ProjTwo"), vec![], false)
        .unwrap();

    let mut server = McpServer::from_storage(s1.clone()).with_registry_path(&cfg_dir);

    // 1. ping
    let ping_resp: Value = serde_json::from_str(
        &server
            .handle_raw_message(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(ping_resp["id"], 1);
    assert!(ping_resp["result"].is_object());

    // 2. list_projects & switch_project
    let lp_val = server
        .call_tool("list_projects", serde_json::json!({}))
        .unwrap();
    assert_eq!(lp_val["total"], 2);
    assert_eq!(lp_val["active_project_id"], "projone");

    let sw_val = server
        .call_tool(
            "switch_project",
            serde_json::json!({ "id_or_name": "ProjTwo", "dry_run": false }),
        )
        .unwrap();
    assert_eq!(sw_val["active_project_id"], "projtwo");

    // Switch back to ProjOne
    server
        .call_tool(
            "switch_project",
            serde_json::json!({ "id_or_name": "projone", "dry_run": false }),
        )
        .unwrap();

    // 3. upsert_component_manifest & promote_component_to_scope
    fs::create_dir_all(proj_one.join("scripts")).unwrap();
    fs::write(proj_one.join("scripts/deploy.sh"), "#!/bin/sh\necho ok\n").unwrap();

    let upsert_val = server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy_scripts",
                "name": "Deploy Scripts",
                "relative_path": "scripts",
                "component_type": "build_scripts",
                "tech_stack": ["shell"]
            }),
        )
        .unwrap();
    assert_eq!(upsert_val["component"]["id"], "deploy_scripts");

    let promote_val = server
        .call_tool(
            "promote_component_to_scope",
            serde_json::json!({
                "component_id": "deploy_scripts"
            }),
        )
        .unwrap();
    assert_eq!(promote_val["scope_id"], "deploy_scripts");
    assert_eq!(promote_val["bound_component"], "deploy_scripts");

    // 4. create_item, list_items, get_item_context, update_item_status, close_item_with_fix, record_regression
    let created = server
        .call_tool(
            "create_item",
            serde_json::json!({
                "item_type": "bug",
                "title": "Deploy script fails on spaces in path",
                "scope_id": "deploy_scripts",
                "severity": "high"
            }),
        )
        .unwrap();
    assert_eq!(created["item_id"], "BUG-0001");

    let listed = server
        .call_tool(
            "list_items",
            serde_json::json!({
                "scope_id": "deploy_scripts",
                "status": "open"
            }),
        )
        .unwrap();
    assert_eq!(listed["total"], 1);

    let ctx = server
        .call_tool(
            "get_item_context",
            serde_json::json!({
                "item_id": "BUG-0001"
            }),
        )
        .unwrap();
    assert_eq!(ctx["item_id"], "BUG-0001");
    assert_eq!(ctx["target_path"], "scripts");

    let updated = server
        .call_tool(
            "update_item_status",
            serde_json::json!({
                "item_id": "BUG-0001",
                "status": "in_progress"
            }),
        )
        .unwrap();
    assert_eq!(updated["status"], "in_progress");

    let closed = server
        .call_tool(
            "close_item_with_fix",
            serde_json::json!({
                "item_id": "BUG-0001",
                "summary": "Quoted path variables in deploy.sh",
                "commit": "fix1234"
            }),
        )
        .unwrap();
    assert_eq!(closed["status"], "closed");
    assert_eq!(closed["previous_fixes_count"], 1);

    let reg = server
        .call_tool(
            "record_regression",
            serde_json::json!({
                "item_id": "BUG-0001",
                "reason": "Still fails when symlink target has spaces"
            }),
        )
        .unwrap();
    assert_eq!(reg["status"], "open");
    assert_eq!(reg["recurrence_count"], 1);

    // 5. resources/list & resources/read
    let res_list: Value = serde_json::from_str(
        &server
            .handle_raw_message(r#"{"jsonrpc":"2.0","id":2,"method":"resources/list"}"#)
            .unwrap(),
    )
    .unwrap();
    let uris: Vec<&str> = res_list["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    assert!(uris.contains(&"nebulous://project"));
    assert!(uris.contains(&"nebulous://items/BUG-0001"));

    let res_read: Value = serde_json::from_str(
        &server
            .handle_raw_message(
                r#"{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"nebulous://items/BUG-0001"}}"#,
            )
            .unwrap(),
    )
    .unwrap();
    assert!(res_read["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .contains("BUG-0001"));

    // 6. Error handling: malformed JSON (-32700), unknown method (-32601), rollback without pin (isError: true)
    let parse_err: Value =
        serde_json::from_str(&server.handle_raw_message("{not valid json").unwrap()).unwrap();
    assert_eq!(parse_err["error"]["code"], -32700);

    let method_err: Value = serde_json::from_str(
        &server
            .handle_raw_message(r#"{"jsonrpc":"2.0","id":4,"method":"unknown/method"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(method_err["error"]["code"], -32601);

    let unpinned_rollback: Value = serde_json::from_str(
        &server
            .handle_raw_message(
                r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"rollback_to_pinned_release","arguments":{"component_id":"deploy_scripts"}}}"#,
            )
            .unwrap(),
    )
    .unwrap();
    assert_eq!(unpinned_rollback["result"]["isError"], true);
    let mut error_keys: Vec<&str> = unpinned_rollback["result"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    error_keys.sort_unstable();
    assert_eq!(error_keys, ["content", "isError", "structuredContent"]);
    assert_eq!(
        unpinned_rollback["result"]["structuredContent"]["status"],
        "error"
    );

    // 7. record_rolling_update on a brand-new dependency without previous_version keeps previous_version = null
    let rolling_new_dep = server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy_scripts",
                "dependency_name": "rsync",
                "new_version": "3.3.0-1",
                "create_tracking_item": false
            }),
        )
        .unwrap();
    assert!(rolling_new_dep["rolling_update"]["previous_version"].is_null());
    assert_eq!(rolling_new_dep["rolling_update"]["new_version"], "3.3.0-1");

    // 8. Content-Length framed stdio session AND newline-delimited malformed line recovery
    let body = r#"{"jsonrpc":"2.0","id":99,"method":"ping"}"#;
    let framed_input = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
    let mut out_buf = Vec::new();
    server
        .serve_io(Cursor::new(framed_input.into_bytes()), &mut out_buf)
        .unwrap();
    let framed_out = String::from_utf8(out_buf).unwrap();
    assert!(framed_out.starts_with("Content-Length: "));
    assert!(framed_out.contains(r#""id":99"#));

    let mixed_lines = "{not valid json\n{\"jsonrpc\":\"2.0\",\"id\":100,\"method\":\"ping\"}\n";
    let mut line_out_buf = Vec::new();
    server
        .serve_io(Cursor::new(mixed_lines.as_bytes()), &mut line_out_buf)
        .unwrap();
    let line_responses: Vec<Value> = String::from_utf8(line_out_buf)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(line_responses.len(), 2);
    assert_eq!(line_responses[0]["error"]["code"], -32700);
    assert_eq!(line_responses[1]["id"], 100);
}

#[test]
fn test_cli_active_directory_and_declared_directory_isolation() {
    use backend_core::McpServer;

    let temp = TempDir::new().expect("should create temp dir");
    let cfg_dir = temp.path().join("nebulous_cfg");
    let proj_dir = temp.path().join("active_proj");
    let untracked_dir = temp.path().join("untracked_folder");
    fs::create_dir_all(&proj_dir).unwrap();
    fs::create_dir_all(&untracked_dir).unwrap();

    // Initialize proj_dir and register it as active in projects.toml
    let proj_str = proj_dir.to_str().unwrap();
    run_neb_json_with_env(
        &["project", "add", proj_str, "--name", "ActiveProj"],
        None,
        &cfg_dir,
    );

    // Create two distinct component subdirectories in proj_dir: `crates/core_lib` and `iso`
    let core_lib_dir = proj_dir.join("crates/core_lib");
    fs::create_dir_all(core_lib_dir.join("src")).unwrap();
    fs::write(
        core_lib_dir.join("Cargo.toml"),
        "[package]\nname = \"core_lib\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(core_lib_dir.join("src/lib.rs"), "pub fn init() {}\n").unwrap();

    let iso_dir = proj_dir.join("iso");
    fs::create_dir_all(&iso_dir).unwrap();
    fs::write(iso_dir.join("build.sh"), "#!/usr/bin/env bash\n").unwrap();

    // 1. Calling `neb list` or `neb ingest` in an uninitialized directory outside any `.tracker/`
    // MUST fail cleanly with TrackerRootNotFound and MUST NOT fall back to `projects.toml`!
    let list_untracked = run_neb_with_env(&["list"], Some(&untracked_dir), &cfg_dir);
    assert!(
        !list_untracked.status.success(),
        "neb list in untracked directory must not fall back to global registry"
    );
    let ingest_untracked = run_neb_with_env(&["ingest"], Some(&untracked_dir), &cfg_dir);
    assert!(
        !ingest_untracked.status.success(),
        "neb ingest in untracked directory must not fall back to global registry"
    );
    // Non-interactive bare `neb` (no TTY) keeps the strict rule; only the interactive TUI
    // falls back to the active registered project.
    let bare_untracked = run_neb_with_env(&[], Some(&untracked_dir), &cfg_dir);
    assert!(
        !bare_untracked.status.success(),
        "non-interactive bare neb in untracked directory must not fall back to global registry"
    );
    assert!(
        String::from_utf8_lossy(&bare_untracked.stderr).contains("neb init"),
        "TrackerRootNotFound error must include an actionable hint"
    );

    // 2. Calling `neb ingest` from a project subdirectory (`crates/core_lib`) without arguments
    // MUST isolate scanning strictly to the active directory (`crates/core_lib`) and NOT scan `iso/`!
    let ingest_from_subdir = run_neb_json_with_env(&["ingest"], Some(&core_lib_dir), &cfg_dir);
    assert_eq!(ingest_from_subdir["total_components"], 1);
    assert_eq!(ingest_from_subdir["components"][0]["id"], "core_lib");

    let storage = TrackerStorage::new(&proj_dir);
    let proj_after_subdir = storage.read_project().unwrap();
    assert_eq!(proj_after_subdir.components.len(), 1);
    assert!(proj_after_subdir.components.find("core_lib").is_some());
    assert!(
        proj_after_subdir.components.find("iso").is_none(),
        "sibling iso/ directory must not be scanned when neb ingest is called inside crates/core_lib"
    );

    // 3. Calling `neb ingest <DECLARED_DIR>` (even from an untracked directory or another subdir)
    // with an explicit path to `iso` isolates scanning strictly to `iso`!
    let iso_abs_str = iso_dir.to_str().unwrap();
    let ingest_declared_abs =
        run_neb_json_with_env(&["ingest", iso_abs_str], Some(&untracked_dir), &cfg_dir);
    assert_eq!(ingest_declared_abs["total_components"], 1);
    assert_eq!(ingest_declared_abs["components"][0]["id"], "iso");

    // Calling `neb ingest --path ../iso` (relative declared path from `crates/` directory)
    let crates_dir = proj_dir.join("crates");
    let ingest_declared_rel =
        run_neb_json_with_env(&["ingest", "--path", "../iso"], Some(&crates_dir), &cfg_dir);
    assert_eq!(ingest_declared_rel["total_components"], 1);
    assert_eq!(ingest_declared_rel["components"][0]["id"], "iso");

    // Calling `neb --root <PROJ> ingest <OUTSIDE_DIR>` must fail validation
    let outside_str = untracked_dir.to_str().unwrap();
    let ingest_outside_root = run_neb_with_env(
        &["--root", proj_str, "ingest", outside_str],
        Some(&proj_dir),
        &cfg_dir,
    );
    assert!(!ingest_outside_root.status.success());

    // Calling `neb --root . list` from a project subdirectory (`crates/core_lib`) resolves `.`
    // against CWD and walks up ancestor directories to find `.tracker/`
    let list_from_dot_root =
        run_neb_with_env(&["--root", ".", "list"], Some(&core_lib_dir), &cfg_dir);
    assert!(
        list_from_dot_root.status.success(),
        "neb --root . list from a project subdirectory should discover ancestor .tracker"
    );

    // 4. MCP `ingest_project_directory` with an absolute subdirectory path inside the active project
    // cleanly strips `project_root` and isolates scanning to that subdirectory
    let mut mcp = McpServer::from_storage(storage).with_registry_path(&cfg_dir);
    let mcp_ingest = mcp
        .call_tool(
            "ingest_project_directory",
            serde_json::json!({
                "subpath": core_lib_dir.to_string_lossy()
            }),
        )
        .expect("MCP ingest_project_directory should accept absolute path inside project_root");
    assert_eq!(mcp_ingest["total_components"], 1);
    assert_eq!(mcp_ingest["components"][0]["id"], "core_lib");

    // 5. MCP and CLI must reject an absolute path outside the active project or a symlink inside
    // the project that resolves outside the active project root
    assert!(mcp
        .call_tool(
            "ingest_project_directory",
            serde_json::json!({
                "subpath": untracked_dir.to_string_lossy()
            }),
        )
        .is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let escape_link = proj_dir.join("escape_link");
        symlink(&untracked_dir, &escape_link).unwrap();

        let cli_escape = run_neb_with_env(
            &["ingest", escape_link.to_str().unwrap()],
            Some(&proj_dir),
            &cfg_dir,
        );
        assert!(
            !cli_escape.status.success(),
            "neb ingest on a symlink resolving outside project_root must fail"
        );

        assert!(mcp
            .call_tool(
                "ingest_project_directory",
                serde_json::json!({
                    "subpath": escape_link.to_string_lossy()
                }),
            )
            .is_err());
    }
}

fn run_neb_ok_with_env(args: &[&str], current_dir: Option<&Path>, config_dir: &Path) -> String {
    let output = run_neb_with_env(args, current_dir, config_dir);
    if !output.status.success() {
        panic!(
            "neb {:?} failed with status {:?}\nstdout:\n{}\nstderr:\n{}",
            args,
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8(output.stdout).expect("stdout should be valid UTF-8")
}

#[test]
fn test_one_command_bootstrap_predictive_scope_and_zero_id_workflow() {
    let temp = TempDir::new().expect("should create temp dir");
    let cfg_dir = temp.path().join("neb_config");
    let repo_dir = temp.path().join("ergonomic_repo");
    fs::create_dir_all(&repo_dir).unwrap();

    // Initialize Git repo
    let repo = Repository::init(&repo_dir).expect("should init git repo");
    {
        let mut cfg = repo.config().unwrap();
        cfg.set_str("user.name", "Flow Dev").unwrap();
        cfg.set_str("user.email", "flow@neb.dev").unwrap();
        let sig = Signature::now("Flow Dev", "flow@neb.dev").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
            .unwrap();
    }

    // Create two workspace crates before `neb init`
    let auth_dir = repo_dir.join("crates/auth_engine");
    fs::create_dir_all(auth_dir.join("src")).unwrap();
    fs::write(
        auth_dir.join("Cargo.toml"),
        "[package]\nname = \"auth_engine\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        auth_dir.join("src/lib.rs"),
        "pub fn verify_token() -> bool { true }\n",
    )
    .unwrap();

    let api_dir = repo_dir.join("crates/api_gateway");
    fs::create_dir_all(api_dir.join("src")).unwrap();
    fs::write(
        api_dir.join("Cargo.toml"),
        "[package]\nname = \"api_gateway\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        api_dir.join("src/lib.rs"),
        "pub fn route() -> &'static str { \"ok\" }\n",
    )
    .unwrap();

    // Commit initial workspace files so git status starts clean
    {
        let mut index = repo.index().unwrap();
        index
            .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
            .unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let sig = Signature::now("Flow Dev", "flow@neb.dev").unwrap();
        repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            "Add initial crates",
            &tree,
            &[&head],
        )
        .unwrap();
    }

    // 1. One-command `neb init` (scaffolds pre_production, production, post_production,
    // auto-ingests workspace crates into scopes across all 3 stages, and registers project)
    let init_human = run_neb_ok_with_env(&["init"], Some(&repo_dir), &cfg_dir);
    assert!(init_human.contains("active phase: pre_production"));
    assert!(init_human.contains("pre_production, production, post_production"));
    assert!(init_human.contains("components ingested: 2"));
    assert!(init_human.contains("Next Suggested Action:"));

    let phases_json = run_neb_json_with_env(&["stage"], Some(&repo_dir), &cfg_dir);
    assert_eq!(phases_json["active_phase"], "pre_production");
    let phase_ids: Vec<&str> = phases_json["phases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        phase_ids,
        vec!["pre_production", "production", "post_production"]
    );

    for stage_id in &phase_ids {
        let scopes_in_stage = run_neb_json_with_env(
            &["scope", "list", "-p", stage_id],
            Some(&repo_dir),
            &cfg_dir,
        );
        let scope_ids: Vec<&str> = scopes_in_stage["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect();
        assert!(scope_ids.contains(&"inbox"));
        assert!(scope_ids.contains(&"auth_engine"));
        assert!(scope_ids.contains(&"api_gateway"));
    }

    let proj_list = run_neb_json_with_env(&["project", "list"], Some(&repo_dir), &cfg_dir);
    assert_eq!(proj_list["total"], 1);

    // 2. Predictive scope inference on `neb feat` / `neb bug` when `--scope` is omitted:
    // (a) Running inside `crates/auth_engine` infers `auth_engine`
    let feat_human = run_neb_ok_with_env(
        &[
            "feat",
            "Support Ed25519 session tokens",
            "--severity",
            "high",
        ],
        Some(&auth_dir),
        &cfg_dir,
    );
    assert!(feat_human.contains("FEAT-0001"));
    assert!(feat_human.contains("pre_production/auth_engine"));
    assert!(feat_human.contains("Next Suggested Action:"));

    // (b) Modifying a file in `crates/api_gateway` and running `neb bug` from repo root infers `api_gateway`
    fs::write(
        api_dir.join("src/lib.rs"),
        "pub fn route() -> &'static str { \"v2\" }\n",
    )
    .unwrap();
    let bug_json = run_neb_json_with_env(
        &[
            "bug",
            "Header timeout on slow upstream",
            "--severity",
            "critical",
        ],
        Some(&repo_dir),
        &cfg_dir,
    );
    assert_eq!(bug_json["id"], "BUG-0001");
    assert_eq!(bug_json["scope_id"], "api_gateway");
    assert_eq!(bug_json["phase_id"], "pre_production");

    // Verify `neb list` human output includes Next Suggested Action
    let list_human = run_neb_ok_with_env(&["list"], Some(&repo_dir), &cfg_dir);
    assert!(list_human.contains("FEAT-0001"));
    assert!(list_human.contains("BUG-0001"));
    assert!(list_human.contains("Next Suggested Action:"));

    // 3. `neb next` JSON and human output (and bare `neb`)
    let next_json = run_neb_json_with_env(&["next"], Some(&repo_dir), &cfg_dir);
    assert_eq!(next_json["active_phase"], "pre_production");
    assert_eq!(next_json["inferred_scope"], "api_gateway");
    let recs = next_json["recommendations"].as_array().unwrap();
    assert!(!recs.is_empty());
    assert_eq!(recs[0]["item_id"], "BUG-0001");

    let next_human = run_neb_ok_with_env(&["next"], Some(&repo_dir), &cfg_dir);
    assert!(next_human.contains("Nebulous What's Next & Active Status"));
    assert!(next_human.contains("BUG-0001"));
    assert!(next_human.contains("Next Suggested Action:"));

    let bare_neb_human = run_neb_ok_with_env(&[], Some(&repo_dir), &cfg_dir);
    assert!(bare_neb_human.contains("Nebulous What's Next & Active Status"));

    // 4. Zero-ID workflow: `neb start` -> `neb context` -> `neb show` -> `neb move prod` -> `neb done -m "..." -c`
    let start_human = run_neb_ok_with_env(&["start", "--copy=false"], Some(&repo_dir), &cfg_dir);
    assert!(start_human.contains("Started BUG-0001 [in_progress]"));
    assert!(start_human.contains("Next Suggested Action:"));

    // Zero-ID `neb context` resolves to active BUG-0001
    let ctx_json = run_neb_json_with_env(&["context", "--refs-only"], Some(&repo_dir), &cfg_dir);
    assert_eq!(ctx_json["item_id"], "BUG-0001");
    assert!(ctx_json["output"]
        .as_str()
        .unwrap()
        .contains("items/BUG-0001/item.toml"));

    // Zero-ID `neb show` resolves to active BUG-0001
    let show_json = run_neb_json_with_env(&["show"], Some(&repo_dir), &cfg_dir);
    assert_eq!(show_json["item"]["id"], "BUG-0001");
    assert_eq!(show_json["item"]["status"], "in_progress");

    // Zero-ID `neb move prod` moves active BUG-0001 from `pre_production` to `production`
    let move_json = run_neb_json_with_env(&["move", "prod"], Some(&repo_dir), &cfg_dir);
    assert_eq!(move_json["id"], "BUG-0001");
    assert_eq!(move_json["from_phase"], "pre_production");
    assert_eq!(move_json["to_phase"], "production");
    assert_eq!(move_json["scope_id"], "api_gateway");

    // Switch stage to `prod` via `neb stage prod`
    let stage_use = run_neb_json_with_env(&["stage", "prod"], Some(&repo_dir), &cfg_dir);
    assert_eq!(stage_use["active_phase"], "production");

    // Zero-ID `neb done -m "Implemented feature" -c` closes BUG-0001 and creates a documented Git commit
    let done_human = run_neb_ok_with_env(
        &["done", "-m", "Implemented feature", "-c"],
        Some(&repo_dir),
        &cfg_dir,
    );
    assert!(done_human.contains("Closed BUG-0001 as closed"));
    assert!(done_human.contains("Implemented feature"));
    assert!(done_human.contains("Next Suggested Action:"));

    let bug_after_done = run_neb_json_with_env(&["show", "BUG-0001"], Some(&repo_dir), &cfg_dir);
    assert_eq!(bug_after_done["item"]["status"], "closed");
    assert_eq!(bug_after_done["phase_id"], "production");
    assert_eq!(
        bug_after_done["history"]["previous_fixes"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let recorded_fix_sha = bug_after_done["history"]["previous_fixes"][0]["commit"]
        .as_str()
        .unwrap();
    let head_commit = repo.head().unwrap().peel_to_commit().unwrap();
    let fix_commit = head_commit.parent(0).unwrap();
    assert_eq!(
        fix_commit.summary().unwrap().unwrap(),
        "[BUG-0001](api_gateway) Implemented feature"
    );
    assert_eq!(
        head_commit.summary().unwrap().unwrap(),
        format!("[BUG-0001](api_gateway) docs: record fix {recorded_fix_sha}")
    );
    let head_tree = head_commit.tree().unwrap();
    assert!(head_tree
        .get_path(Path::new(
            ".tracker/phases/production/domains/api_gateway/items/BUG-0001/item.toml"
        ))
        .is_ok());
}

#[test]
fn test_tui_amber_on_black_palette_nebula_header_and_responsive_scaling_locks() {
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::{
        render_to_buffer, render_to_string, select_nebula_banner, BannerTier, CreateField,
        PaneFocus, TuiApp, AMBER_ALERT, AMBER_BRIGHT, AMBER_DIM, AMBER_PRIMARY, BG_BLACK,
        MIN_TERM_HEIGHT, MIN_TERM_WIDTH, PANEL_BG,
    };
    use ratatui::style::Color;

    let temp = TempDir::new().expect("should create temp dir for TUI test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "NebulousTuiTest").unwrap();
    let crate_dir = root.join("crates/core_engine");
    fs::create_dir_all(&crate_dir).unwrap();
    storage
        .create_scope(
            Some("pre_production"),
            "core_engine",
            "crates/core_engine",
            vec!["rust".to_string()],
            Some("Core engine scope".to_string()),
        )
        .unwrap();

    storage
        .create_bug(
            "CRT amber contrast validation",
            Some("pre_production"),
            Some("core_engine"),
            Severity::High,
            Some("Ensure pure #000000 background and #FFB000/#FFD866 foregrounds."),
        )
        .unwrap();

    let mut app = TuiApp::new(storage.clone(), Some(crate_dir.clone())).unwrap();
    assert_eq!(app.active_stage, "pre_production");
    assert_eq!(app.inferred_scope, "core_engine");

    // 1. Verify Amber-on-Black color cells across the rendered Buffer at wide (120x36) dimensions
    let wide_buf = render_to_buffer(&mut app, 120, 36);
    let mut found_amber_primary = false;
    let mut found_amber_bright = false;
    let mut found_amber_dim = false;

    for y in 0..36 {
        for x in 0..120 {
            let cell = wide_buf.cell((x, y)).unwrap();
            assert!(
                cell.bg == BG_BLACK || cell.bg == PANEL_BG,
                "Every cell background in main workspace must be pure CRT black (0,0,0) or PANEL_BG (12,8,0), found {:?} at ({x},{y})",
                cell.bg
            );
            if cell.fg == Color::Rgb(255, 176, 0) {
                found_amber_primary = true;
            }
            if cell.fg == Color::Rgb(255, 216, 102) {
                found_amber_bright = true;
            }
            if cell.fg == Color::Rgb(153, 99, 0) {
                found_amber_dim = true;
            }
        }
    }
    assert_eq!(BG_BLACK, Color::Rgb(0, 0, 0));
    assert_eq!(AMBER_PRIMARY, Color::Rgb(255, 176, 0));
    assert_eq!(AMBER_BRIGHT, Color::Rgb(255, 216, 102));
    assert_eq!(AMBER_DIM, Color::Rgb(153, 99, 0));
    assert_eq!(AMBER_ALERT, Color::Rgb(255, 85, 0));
    assert!(
        found_amber_primary,
        "Buffer must contain #FFB000 primary amber cells"
    );
    assert!(
        found_amber_bright,
        "Buffer must contain #FFD866 bright gold cells"
    );
    assert!(
        found_amber_dim,
        "Buffer must contain #996300 dim amber cells"
    );

    // 2. Verify ASCII Nebula header and centered NEBULOUS art render completely unclipped
    // across both wide (120x36) and compact (80x24) terminal dimensions
    let full_banner = select_nebula_banner(120, 36);
    assert_eq!(full_banner.tier, BannerTier::Full);
    assert_eq!(full_banner.height, 5);
    assert_eq!(full_banner.cols, 76);

    let wide_str = render_to_string(&mut app, 120, 36);
    assert!(wide_str.contains("░▒▓ ( ✦"));
    assert!(wide_str.contains("✦ ) ▓▒░"));
    assert!(wide_str.contains("N E B U L O U S"));
    assert!(wide_str.contains("███╗  ████╗"));
    assert!(wide_str.contains("NEBULOUS COMMAND TRACKER"));
    assert!(wide_str.contains("[1] Pre-Production"));
    assert!(wide_str.contains("[2] Production"));
    assert!(wide_str.contains("[3] Post-Production"));
    assert!(wide_str.contains("WHAT'S NEXT:"));
    assert!(wide_str.contains("BUG-0001"));

    let compact_banner = select_nebula_banner(80, 24);
    assert_eq!(compact_banner.tier, BannerTier::Compact);
    assert_eq!(compact_banner.height, 3);
    assert_eq!(compact_banner.cols, 60);

    let compact_str = render_to_string(&mut app, 80, 24);
    assert!(compact_str.contains("╔═╗ N E B U L O U S ╔═╗"));
    assert!(compact_str.contains("╚══════════ ✦ NEBULOUS ✦ ══════════╝"));
    assert!(compact_str.contains("░▒▓( ✦"));
    assert!(compact_str.contains("✦ )▓▒░"));
    assert!(compact_str.contains("WHAT'S NEXT:"));
    assert!(compact_str.contains("BUG-0001"));

    // 3. Verify all required modal fields (Title, Scope, Stage, Severity) remain visible
    // and functional at compact dimensions (80x24), and empty-title submission triggers [REQUIRED FIELD LOCK]
    app.press_char('b').unwrap();
    let modal_compact_str = render_to_string(&mut app, 80, 24);
    assert!(modal_compact_str.contains("NEW BUG CAPTURE"));
    assert!(modal_compact_str.contains("[1] Title *REQUIRED*"));
    assert!(modal_compact_str.contains("[2] Scope *REQUIRED*"));
    assert!(modal_compact_str.contains("core_engine"));
    assert!(modal_compact_str.contains("[3] Stage *REQUIRED*"));
    assert!(modal_compact_str.contains("pre_production"));
    assert!(modal_compact_str.contains("[4] Severity *REQUIRED*"));
    assert!(modal_compact_str.contains("medium"));
    assert!(modal_compact_str.contains("[5] Description"));

    // Attempting to submit with empty Title engages [REQUIRED FIELD LOCK] in AMBER_ALERT and keeps focus locked on Title
    app.press_key(KeyCode::Enter).unwrap();
    assert!(
        app.modal.is_some(),
        "Modal must stay open when Title is empty"
    );
    let lock_buf = render_to_buffer(&mut app, 80, 24);
    let lock_str = render_to_string(&mut app, 80, 24);
    assert!(lock_str.contains("[REQUIRED FIELD LOCK]"));
    let mut found_alert_color = false;
    for y in 0..24 {
        for x in 0..80 {
            if lock_buf.cell((x, y)).unwrap().fg == AMBER_ALERT {
                found_alert_color = true;
            }
        }
    }
    assert!(
        found_alert_color,
        "Empty required field submission must render AMBER_ALERT (#FF5500) indicator"
    );

    // Type a very long title to verify horizontal cursor-window scrolling never clips the modal or panics, then submit
    let long_title = "Prevent field clipping in compact 80x24 modals with horizontal scroll window";
    app.type_text(long_title).unwrap();
    let scrolled_modal_str = render_to_string(&mut app, 80, 24);
    assert!(
        scrolled_modal_str.contains("horizontal scroll window█"),
        "Long text input must scroll horizontally to keep cursor visible"
    );

    // Tab through Scope, Stage, Severity (bump to High), Description, and press Enter to create BUG-0002
    app.press_key(KeyCode::Tab).unwrap(); // Scope
    app.press_key(KeyCode::Tab).unwrap(); // Stage
    app.press_key(KeyCode::Tab).unwrap(); // Severity
    app.press_key(KeyCode::Right).unwrap(); // Medium -> High
    app.press_key(KeyCode::Tab).unwrap(); // Description
    app.type_text("Verified via TestBackend at 80x24").unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert!(
        app.modal.is_none(),
        "Modal should close after valid submission"
    );
    assert!(app.items.iter().any(|i| i.id == "BUG-0002"));

    // Test interactive hotkeys: 's' (Start Work), 'm' (Move Stage to Production via '2'), 'd' (Close with empty summary guard then valid summary)
    app.press_char('s').unwrap();
    assert!(app.active_timer.is_some());

    app.press_char('m').unwrap();
    let move_modal_str = render_to_string(&mut app, 80, 24);
    assert!(move_modal_str.contains("MOVE"));
    assert!(move_modal_str.contains("[2] Production"));
    app.press_char('2').unwrap();
    assert_eq!(app.active_stage, "production");

    // Open close modal ('d'), clear summary to trigger [REQUIRED FIELD LOCK], then enter summary and close
    app.press_char('d').unwrap();
    let close_modal_str = render_to_string(&mut app, 80, 24);
    assert!(close_modal_str.contains("COMPLETE / CLOSE"));
    assert!(close_modal_str.contains("Resolved "));

    // Clear pre-filled summary and test required field lock on Close modal
    if let Some(nebulous_cli::tui::ActiveModal::Close(ref mut c)) = app.modal {
        c.summary.clear();
    }
    app.press_key(KeyCode::Enter).unwrap();
    let close_lock_str = render_to_string(&mut app, 80, 24);
    assert!(close_lock_str.contains("[REQUIRED FIELD LOCK]"));

    app.type_text("Completed TUI modal verification").unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert!(app.modal.is_none());

    // Verify pane focus cycling (Tab / BackTab) and Bounded Agent Context scrolling in Details pane
    assert_eq!(app.focus, PaneFocus::Items);
    app.press_key(KeyCode::Tab).unwrap();
    assert_eq!(app.focus, PaneFocus::Details);
    app.press_char('J').unwrap();
    app.press_char('J').unwrap();
    app.press_char('J').unwrap();
    let scrolled_details_str = render_to_string(&mut app, 120, 36);
    assert!(
        scrolled_details_str.contains("Bounded Agent Context")
            || scrolled_details_str.contains("Bounded Agent Task"),
        "Details pane must render Bounded Agent Context section when scrolled"
    );
    app.press_key(KeyCode::Tab).unwrap();
    assert_eq!(app.focus, PaneFocus::Scopes);
    app.press_key(KeyCode::BackTab).unwrap();
    assert_eq!(app.focus, PaneFocus::Details);

    // Verify Scope/Stage [REQUIRED FIELD LOCK] clears when cycled via Left/Right arrows,
    // custom typed scope auto-creates cleanly, and wide UTF-8 / CJK characters scroll without overflow at 64x20
    app.open_create_modal(backend_core::ItemType::Feature);
    let cjk_title = "✦ 琥珀色终端宽字符边界ロック検証 — Wide UTF-8 CJK Nebula Test ✦";
    app.type_text(cjk_title).unwrap();
    let cjk_modal_str = render_to_string(&mut app, MIN_TERM_WIDTH, MIN_TERM_HEIGHT);
    assert!(
        cjk_modal_str.contains("Wide UTF-8 CJK Nebula Test ✦█"),
        "Multi-byte and double-width CJK characters must scroll cleanly inside 64x20 modal field"
    );

    // Clear Scope, trigger [REQUIRED FIELD LOCK] on Scope, then clear lock via Right arrow key
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref mut c)) = app.modal {
        c.scope.clear();
    }
    app.press_key(KeyCode::Enter).unwrap();
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref c)) = app.modal {
        assert_eq!(c.required_lock_field, Some(CreateField::Scope));
        assert_eq!(c.focused_field, CreateField::Scope);
    } else {
        panic!("Expected Create modal to stay open on empty Scope");
    }
    app.press_key(KeyCode::Right).unwrap();
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref c)) = app.modal {
        assert_eq!(
            c.required_lock_field, None,
            "Cycling Scope via Right arrow must clear required_lock_field"
        );
    }

    // Type a custom new scope name ("custom_tui_scope") and submit
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref mut c)) = app.modal {
        c.scope = "custom_tui_scope".to_string();
        c.focused_field = CreateField::Description;
    }
    let min_locked_modal = render_to_string(&mut app, MIN_TERM_WIDTH, MIN_TERM_HEIGHT);
    assert!(min_locked_modal.contains("[5] Description"));
    app.press_key(KeyCode::Enter).unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert!(
        app.modal.is_none(),
        "Submitting Create modal with a new custom scope name should auto-create scope and succeed"
    );
    assert!(app
        .items
        .iter()
        .any(|i| i.id == "FEAT-0001" && i.scope_id == "custom_tui_scope"));

    // Switch to empty stage 3 (post_production) and verify pressing 's' with 0 items does not error
    app.press_char('3').unwrap();
    assert_eq!(app.active_stage, "post_production");
    assert!(app.items.is_empty());
    app.press_char('s').unwrap();

    // 4. Resizing below 64x20 engages the non-deforming minimum-size scaling lock view cleanly without panicking
    for (tiny_w, tiny_h) in [(63, 20), (64, 19), (50, 14), (20, 6), (5, 2)] {
        let guard_str = render_to_string(&mut app, tiny_w, tiny_h);
        if tiny_w >= 50 && tiny_h >= 12 {
            assert!(
                guard_str.contains("SCALING LOCK"),
                "Viewport {tiny_w}x{tiny_h} must render SCALING LOCK guard"
            );
            assert!(
                guard_str.contains(&format!(
                    "Current: {tiny_w}x{tiny_h} | Minimum Locked: 64x20"
                )),
                "Viewport {tiny_w}x{tiny_h} must display current vs minimum locked dimensions"
            );
            assert!(
                guard_str.contains("NEBULOUS"),
                "Viewport {tiny_w}x{tiny_h} must keep compact NEBULOUS logo visible"
            );
        }
    }
}

#[test]
fn test_project_add_scaffolds_canonical_stages_and_no_use_flag() {
    let temp = TempDir::new().expect("should create temp dir");
    let cfg_dir = temp.path().join("nebulous_config");
    let proj_one = temp.path().join("proj_one");
    let proj_two = temp.path().join("proj_two");
    let proj_three = temp.path().join("proj_three");
    fs::create_dir_all(&proj_one).unwrap();
    fs::create_dir_all(&proj_two).unwrap();
    fs::create_dir_all(&proj_three).unwrap();

    let one_str = proj_one.to_str().unwrap();
    let two_str = proj_two.to_str().unwrap();
    let three_str = proj_three.to_str().unwrap();

    // 1. `neb project add <tmp>` on a directory without `.tracker/` creates phases
    // pre_production, production and post_production, with active_phase pre_production
    let add_one = run_neb_json_with_env(
        &["project", "add", one_str, "--name", "ProjOne"],
        None,
        &cfg_dir,
    );
    assert_eq!(add_one["action"], "add");
    assert_eq!(add_one["id"], "projone");
    assert_eq!(add_one["active_project_id"], "projone");

    let storage_one = TrackerStorage::new(&proj_one);
    let project_one = storage_one
        .read_project()
        .expect("should read initialized project.toml");
    assert_eq!(project_one.project.active_phase, "pre_production");
    let phase_ids: Vec<&str> = project_one
        .phases
        .registry
        .iter()
        .map(|p| p.id.as_str())
        .collect();
    assert_eq!(
        phase_ids,
        vec!["pre_production", "production", "post_production"]
    );

    // 2. `--no-use` leaves the previously active project active
    let add_two = run_neb_json_with_env(
        &["project", "add", two_str, "--name", "ProjTwo", "--no-use"],
        None,
        &cfg_dir,
    );
    assert_eq!(add_two["action"], "add");
    assert_eq!(add_two["id"], "projtwo");
    assert_eq!(add_two["active_project_id"], "projone");

    let list_after_no_use = run_neb_json_with_env(&["project", "list"], None, &cfg_dir);
    assert_eq!(list_after_no_use["active_project_id"], "projone");

    // 3. `--use` is still accepted
    let add_three = run_neb_json_with_env(
        &["project", "add", three_str, "--name", "ProjThree", "--use"],
        None,
        &cfg_dir,
    );
    assert_eq!(add_three["action"], "add");
    assert_eq!(add_three["id"], "projthree");
    assert_eq!(add_three["active_project_id"], "projthree");
}

#[test]
fn test_task_quick_capture_show_and_close() {
    let temp = TempDir::new().expect("should create temp dir");
    let root_str = temp.path().to_str().unwrap();

    run_neb_json(&["--root", root_str, "init", "--name", "TaskCliTest"], None);
    run_neb_json(
        &[
            "--root", root_str, "scope", "add", "docs", "--target", "docs",
        ],
        None,
    );

    let task_json = run_neb_json(
        &[
            "--root",
            root_str,
            "task",
            "Untrack build dir",
            "-s",
            "docs",
        ],
        None,
    );
    assert_eq!(task_json["id"], "TASK-0001");
    assert_eq!(task_json["type"], "task");
    assert_eq!(task_json["scope_id"], "docs");

    let show_json = run_neb_json(&["--root", root_str, "show", "TASK-0001"], None);
    assert_eq!(show_json["item"]["type"], "task");

    let scope_list_json = run_neb_json(&["--root", root_str, "scope", "list"], None);
    let docs_scope = scope_list_json["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "docs")
        .expect("should find docs scope");
    assert_eq!(docs_scope["tasks_count"], 1);

    let done_json = run_neb_json(
        &[
            "--root",
            root_str,
            "done",
            "TASK-0001",
            "-m",
            "Untracked build dir",
        ],
        None,
    );
    assert_eq!(done_json["status"], "closed");
}

#[test]
fn test_tui_t_key_opens_task_capture_and_creates_task() {
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::{render_to_string, TuiApp};

    let temp = TempDir::new().expect("should create temp dir for TUI task test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiTaskTest").unwrap();
    let mut app = TuiApp::new(storage, None).unwrap();

    let idle_str = render_to_string(&mut app, 120, 36);
    assert!(idle_str.contains("[t] Task"));

    app.press_char('t').unwrap();
    let modal_str = render_to_string(&mut app, 80, 24);
    assert!(modal_str.contains("NEW TASK CAPTURE"));

    app.type_text("Untrack build dir").unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert!(app.modal.is_none());
    assert!(app.items.iter().any(|i| i.id == "TASK-0001"));
}

#[test]
fn tui_timer_renders_wall_clock_minutes() {
    use backend_core::time::format_timestamp;
    use backend_core::{ActiveTimer, TimerStatus};
    use jiff::{SignedDuration, Timestamp};
    use nebulous_cli::tui::{render_to_string, TuiApp};

    let temp = TempDir::new().expect("should create temp dir for TUI timer test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiTimerTest").unwrap();
    let mut app = TuiApp::new(storage, None).unwrap();

    let started_at = format_timestamp(Timestamp::now() - SignedDuration::from_mins(7));
    app.active_timer = Some(TimerStatus {
        timer: ActiveTimer::new(
            "BUG-0001",
            Some("pre_production".to_string()),
            Some("inbox".to_string()),
            started_at,
        ),
        elapsed_minutes: 0,
        elapsed_seconds: 0,
    });

    let rendered = render_to_string(&mut app, 120, 40);
    assert!(
        rendered.contains("7m"),
        "expected rendered TUI to contain '7m', got:\n{rendered}"
    );
}

#[test]
fn test_plan_import_dry_run_write_and_rerun() {
    let temp = TempDir::new().expect("should create temp dir for plan import test");
    let root_str = temp.path().to_str().unwrap();
    run_neb_ok(&["--root", root_str, "init", "--name", "PlanCliTest"], None);

    let plan_path = temp.path().join("PLAN.md");
    let plan_str = plan_path.to_str().unwrap();
    fs::write(
        &plan_path,
        r#"# Synthetic Plan

## Step Execution Roadmap

### Up Next

| # | Step | Command | Scope | Target Files | Waits on |
| :---: | :--- | :---: | :--- | :--- | :--- |
| 1 | **STEP 2A** | `/goal` | Build widget module | `src/widget.rs` (NEW) | — |
| 2 | **STEP 2B** | `/boost` | Wire app loop | `src/app.rs` | — |

### Completed

| Step ID | Status | Command | Scope | Target Files |
| :--- | :---: | :---: | :--- | :--- |
| **STEP 1A** | **COMPLETED** (`abc1234`) | `/goal` | Bootstrap workspace | `Cargo.toml` |
"#,
    )
    .expect("should write synthetic plan file");

    let dry_stdout = run_neb_ok(&["--root", root_str, "plan", "import", plan_str], None);
    assert!(dry_stdout.contains("CREATE (new) ← STEP 2A"));
    assert!(dry_stdout.contains("dry run: nothing written; re-run with --write"));

    let list_json = run_neb_json(&["--root", root_str, "list"], None);
    assert_eq!(list_json["total"], 0);

    let write_json = run_neb_json(
        &["--root", root_str, "plan", "import", plan_str, "--write"],
        None,
    );
    let created = write_json["created"]
        .as_array()
        .expect("created should be array");
    assert_eq!(created.len(), 2);
    assert_eq!(created[0]["step_id"], "STEP 2A");
    assert!(created[0]["item_id"]
        .as_str()
        .expect("item_id should be string")
        .starts_with("TASK-"));

    let rerun_stdout = run_neb_ok(
        &["--root", root_str, "plan", "import", plan_str, "--write"],
        None,
    );
    assert!(!rerun_stdout.contains("CREATE"));
    assert!(rerun_stdout.contains("UNCHANGED 2"));
    assert!(!rerun_stdout.contains("dry run"));
}

#[test]
fn test_plan_import_missing_roadmap_section_fails_with_heading() {
    let temp = TempDir::new().expect("should create temp dir for invalid plan import test");
    let root_str = temp.path().to_str().unwrap();
    run_neb_ok(&["--root", root_str, "init", "--name", "PlanCliTest"], None);

    let plan_path = temp.path().join("INVALID_PLAN.md");
    let plan_str = plan_path.to_str().unwrap();
    fs::write(&plan_path, "# Synthetic Plan\n\nNo roadmap section here.\n")
        .expect("should write invalid plan file");

    let output = run_neb(&["--root", root_str, "plan", "import", plan_str], None);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("## Step Execution Roadmap"),
        "expected stderr to mention '## Step Execution Roadmap', got: {stderr}"
    );
}

#[test]
fn start_dry_run_changes_nothing() {
    let temp = TempDir::new().expect("should create temp dir for start dry-run test");
    let root_str = temp.path().to_str().unwrap();

    run_neb_ok(&["--root", root_str, "init", "--name", "DryRunTest"], None);
    run_neb_ok(&["--root", root_str, "bug", "Test dry run bug"], None);

    let stdout = run_neb_ok(&["--root", root_str, "start", "--dry-run"], None);
    assert!(
        stdout.contains("Would start BUG-0001"),
        "expected stdout to contain 'Would start BUG-0001', got: {stdout}"
    );
    assert!(
        !temp.path().join(".tracker/.timer.toml").exists(),
        ".tracker/.timer.toml should not exist after --dry-run"
    );

    let show_json = run_neb_json(&["--root", root_str, "show", "BUG-0001"], None);
    assert_eq!(show_json["item"]["status"], "open");
}

#[test]
fn filter_typing_does_not_reload_disk() {
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::TuiApp;

    let temp = TempDir::new().expect("should create temp dir for filter test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiFilterTest").unwrap();
    storage
        .create_bug("First bug", None, None, Severity::Medium, None)
        .unwrap();

    let mut app = TuiApp::new(storage.clone(), None).unwrap();
    assert!(app.items.iter().any(|i| i.id == "BUG-0001"));

    storage
        .create_bug("Second bug", None, None, Severity::Medium, None)
        .unwrap();

    app.press_char('/').unwrap();
    app.press_char('B').unwrap();
    assert!(app.items.iter().any(|i| i.id == "BUG-0001"));
    assert!(!app.items.iter().any(|i| i.id == "BUG-0002"));

    app.press_key(KeyCode::Esc).unwrap();
    app.press_char('r').unwrap();
    assert!(app.items.iter().any(|i| i.id == "BUG-0002"));
}

#[test]
fn unknown_scope_needs_second_enter() {
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::{ActiveModal, TuiApp};

    let temp = TempDir::new().expect("should create temp dir for unknown scope test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiUnknownScopeTest").unwrap();
    let mut app = TuiApp::new(storage.clone(), None).unwrap();
    let stage = app.active_stage.clone();

    app.press_char('b').unwrap();
    if let Some(ActiveModal::Create(ref mut c)) = app.modal {
        c.title = "x".to_string();
        c.scope = "newscope".to_string();
    } else {
        panic!("expected Create modal to be open");
    }

    app.press_key(KeyCode::Enter).unwrap();
    assert!(app.modal.is_some());
    assert!(storage.read_scope(&stage, "newscope").is_err());

    app.press_key(KeyCode::Enter).unwrap();
    assert!(app.modal.is_none());
    assert!(storage.read_scope(&stage, "newscope").is_ok());
    assert!(app
        .items
        .iter()
        .any(|i| i.id == "BUG-0001" && i.scope_id == "newscope"));
}

#[test]
fn tui_stage_keys_do_not_change_active_phase() {
    use nebulous_cli::tui::TuiApp;

    let temp = TempDir::new().expect("should create temp dir for TUI stage keys test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiStageKeysTest").unwrap();
    storage.set_active_phase("production").unwrap();

    let mut app = TuiApp::new(storage.clone(), None).unwrap();
    assert_eq!(app.active_stage, "production");

    app.press_char('3').unwrap();
    assert_eq!(app.active_stage, "post_production");
    assert_eq!(
        storage.read_project().unwrap().project.active_phase,
        "production"
    );
}

#[test]
fn quarantined_timer_note_on_next() {
    let temp = TempDir::new().expect("should create temp dir for quarantined timer note test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "QuarantineNoteTest").unwrap();
    fs::write(temp.path().join(".tracker/.timer.toml"), "garbage = [")
        .expect("should write corrupt .timer.toml");

    let output = run_neb(&["--root", root_str, "next"], None);
    assert!(
        output.status.success(),
        "neb next should succeed even with corrupt timer"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(".timer.toml.bak"),
        "expected stderr to contain '.timer.toml.bak', got: {stderr}"
    );
    assert!(
        !stdout.contains(".timer.toml.bak"),
        "expected stdout not to contain '.timer.toml.bak', got: {stdout}"
    );
}

#[test]
fn cli_component_pin_rejects_invalid_dep_without_mutating_manifest() {
    let temp = TempDir::new().expect("create temp dir for component pin validation test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "PinValidationTest").unwrap();
    let comp_dir = temp.path().join("pkg");
    fs::create_dir_all(&comp_dir).expect("create component subdir");

    let init_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "init",
            "pkg",
            "--id",
            "pkg",
            "--name",
            "Package Component",
            "--type",
            "custom",
        ],
        None,
    );
    assert!(
        init_out.status.success(),
        "component init should succeed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let manifest_before = fs::read(&manifest_path).expect("read manifest before pin");

    let pin_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "pin",
            "pkg",
            "--dep",
            "good=1.0",
            "--dep",
            "badpair",
        ],
        None,
    );
    assert!(
        !pin_out.status.success(),
        "component pin with invalid --dep must exit non-zero"
    );

    let manifest_after = fs::read(&manifest_path).expect("read manifest after failed pin");
    assert_eq!(
        manifest_after, manifest_before,
        "nebulous.component.toml must remain byte-for-byte unchanged on invalid --dep"
    );
}

#[test]
fn cli_move_single_item_id_arg_is_rejected() {
    let temp = TempDir::new().expect("create temp dir for single-arg move guard test");
    let root_str = temp.path().to_str().unwrap();

    let storage = TrackerStorage::init_standard(temp.path(), "MoveGuardTest").unwrap();
    let (_loc, created) = storage
        .create_bug("Guard single-arg move", None, None, Severity::Medium, None)
        .unwrap();
    assert_eq!(created.manifest.item.id, "BUG-0001");
    let before_loc = storage.locate_item("BUG-0001").unwrap();

    let output = run_neb(&["--root", root_str, "move", "BUG-0001"], None);
    assert!(
        !output.status.success(),
        "neb move BUG-0001 without target stage must exit non-zero"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.to_ascii_lowercase().contains("target stage"),
        "expected stderr to mention target stage, got: {stderr}"
    );

    let after_loc = storage.locate_item("BUG-0001").unwrap();
    assert_eq!(
        after_loc.phase_id, before_loc.phase_id,
        "BUG-0001 must not move when target stage is omitted"
    );
}

#[test]
fn cli_sync_index_prints_task_counter() {
    let temp = TempDir::new().expect("create temp dir for sync-index task counter test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "SyncIndexTaskTest").unwrap();
    let created = run_neb_ok(
        &["--root", root_str, "task", "Verify task counter output"],
        None,
    );
    assert!(
        created.contains("TASK-0001"),
        "expected created task output to contain TASK-0001, got: {created}"
    );

    let stdout = run_neb_ok(&["--root", root_str, "sync-index"], None);
    assert!(
        stdout.contains("task=1"),
        "expected sync-index output to contain 'task=1', got: {stdout}"
    );
}

#[test]
fn cli_rollback_explicit_item_propagates_error() {
    let temp = TempDir::new().expect("create temp dir for explicit rollback item test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "RollbackExplicitItemTest").unwrap();
    let comp_dir = temp.path().join("pkg");
    fs::create_dir_all(&comp_dir).expect("create component subdir");

    let init_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "init",
            "pkg",
            "--id",
            "pkg",
            "--name",
            "Package Component",
            "--type",
            "custom",
        ],
        None,
    );
    assert!(
        init_out.status.success(),
        "component init should succeed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let pin_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "pin",
            "pkg",
            "--commit",
            "good1234",
        ],
        None,
    );
    assert!(
        pin_out.status.success(),
        "component pin should succeed: {}",
        String::from_utf8_lossy(&pin_out.stderr)
    );

    let rollback_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "rollback",
            "pkg",
            "--no-restore",
            "--item",
            "BUG-9999",
        ],
        None,
    );
    assert!(
        !rollback_out.status.success(),
        "component rollback with missing explicit --item must exit non-zero"
    );
    let stderr = String::from_utf8_lossy(&rollback_out.stderr);
    assert!(
        stderr.contains("BUG-9999"),
        "expected stderr to reference BUG-9999, got: {stderr}"
    );
}

#[test]
fn cli_rollback_explicit_missing_item_leaves_manifest_unmodified() {
    let temp = TempDir::new().expect("create temp dir for explicit rollback atomicity test");
    let root_str = temp.path().to_str().unwrap();

    let storage = TrackerStorage::init_standard(temp.path(), "RollbackManifestUnmodified").unwrap();
    let comp_dir = temp.path().join("pkg");
    fs::create_dir_all(&comp_dir).expect("create component subdir");

    let init_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "init",
            "pkg",
            "--id",
            "pkg",
            "--name",
            "Package Component",
            "--type",
            "custom",
        ],
        None,
    );
    assert!(
        init_out.status.success(),
        "component init should succeed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let pin_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "pin",
            "pkg",
            "--commit",
            "good1234",
            "--dep",
            "tool-a=1.0.0",
        ],
        None,
    );
    assert!(
        pin_out.status.success(),
        "component pin should succeed: {}",
        String::from_utf8_lossy(&pin_out.stderr)
    );

    storage
        .record_component_rolling_update(
            "pkg",
            backend_core::RollingUpdateEntry {
                dependency_name: "tool-a".to_string(),
                kind: "package".to_string(),
                previous_version: Some("1.0.0".to_string()),
                new_version: "2.0.0".to_string(),
                tracked_item_id: None,
                status: "failed".to_string(),
                ..Default::default()
            },
        )
        .expect("record rolling update to diverge manifest from pinned release");

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let before = fs::read(&manifest_path).expect("read component manifest before rollback");

    let rollback_out = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "rollback",
            "pkg",
            "--item",
            "BUG-9999",
        ],
        None,
    );
    assert!(
        !rollback_out.status.success(),
        "component rollback with missing explicit --item must exit non-zero"
    );
    let stderr = String::from_utf8_lossy(&rollback_out.stderr);
    assert!(
        stderr.contains("BUG-9999"),
        "expected stderr to reference BUG-9999, got: {stderr}"
    );

    let after = fs::read(&manifest_path).expect("read component manifest after failed rollback");
    assert_eq!(
        after, before,
        "nebulous.component.toml must remain unmodified when explicit --item is missing"
    );
}

#[test]
fn cli_start_uses_root_cwd_and_warns_capped_timer() {
    use backend_core::ActiveTimer;

    let temp = TempDir::new().expect("create temp dir for start capped timer test");
    let other_cwd = TempDir::new().expect("create separate cwd dir");
    let root_str = temp.path().to_str().unwrap();

    let storage = TrackerStorage::init_standard(temp.path(), "StartCappedTimerTest").unwrap();
    let mut project = storage.read_project().unwrap();
    project.metrics.max_session_minutes = 1;
    storage.write_project(&project).unwrap();

    let (_loc1, bug1) = storage
        .create_bug("First bug", None, None, Severity::Medium, None)
        .unwrap();
    let (_loc2, bug2) = storage
        .create_bug("Second bug", None, None, Severity::Medium, None)
        .unwrap();
    assert_eq!(bug1.manifest.item.id, "BUG-0001");
    assert_eq!(bug2.manifest.item.id, "BUG-0002");

    let bug1_loc = storage.locate_item("BUG-0001").unwrap();
    let five_mins_ago = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(5)).to_string();
    let timer = ActiveTimer::new(
        "BUG-0001",
        Some(bug1_loc.phase_id),
        Some(bug1_loc.scope_id),
        five_mins_ago,
    );
    fs::write(
        temp.path().join(".tracker/.timer.toml"),
        timer.to_toml_string().unwrap(),
    )
    .expect("seed active timer on BUG-0001");

    let output = run_neb(
        &["--root", root_str, "start", "BUG-0002", "--copy=false"],
        Some(other_cwd.path()),
    );
    assert!(
        output.status.success(),
        "neb start BUG-0002 should succeed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Warning: BUG-0001 session ran") && stderr.contains("logged 1m"),
        "expected stderr to contain capped-session warning for BUG-0001, got: {stderr}"
    );
}

#[test]
fn cli_timer_stop_and_status_accept_lowercase_id() {
    let temp = TempDir::new().expect("create temp dir for lowercase timer ID test");
    let root_str = temp.path().to_str().unwrap();

    let storage = TrackerStorage::init_standard(temp.path(), "LowercaseTimerIdTest").unwrap();
    let (_loc, bug) = storage
        .create_bug("Timer bug", None, None, Severity::Medium, None)
        .unwrap();
    assert_eq!(bug.manifest.item.id, "BUG-0001");

    run_neb_ok(&["--root", root_str, "timer", "start", "BUG-0001"], None);

    let status_out = run_neb_ok(
        &["--root", root_str, "timer", "status", "bug-0001", "--json"],
        None,
    );
    let status_json: Value =
        serde_json::from_str(&status_out).expect("timer status output should be valid JSON");
    assert_eq!(status_json["active"], true);
    assert_eq!(status_json["item_id"], "BUG-0001");

    let stop_out = run_neb_ok(
        &["--root", root_str, "timer", "stop", "bug-0001", "--json"],
        None,
    );
    let stop_json: Value =
        serde_json::from_str(&stop_out).expect("timer stop output should be valid JSON");
    assert_eq!(stop_json["action"], "stop");
    assert_eq!(stop_json["active"], false);
    assert_eq!(stop_json["item_id"], "BUG-0001");

    let after_stop = run_neb_json(&["--root", root_str, "timer", "status"], None);
    assert_eq!(after_stop["active"], false);
}

#[test]
fn cli_component_init_rejects_invalid_type() {
    let temp = TempDir::new().expect("create temp dir for invalid component type test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "InvalidComponentTypeTest").unwrap();
    fs::create_dir_all(temp.path().join("pkg")).expect("create pkg directory");

    let output = run_neb(
        &[
            "--root",
            root_str,
            "component",
            "init",
            "pkg",
            "--type",
            "not_a_real_type",
        ],
        None,
    );
    assert!(
        !output.status.success(),
        "component init with invalid --type should fail"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Validation error") || stderr.contains("not_a_real_type"),
        "expected validation error mentioning invalid type, got: {stderr}"
    );
    assert!(
        !temp.path().join("pkg/nebulous.component.toml").exists(),
        "invalid component init must not write pkg/nebulous.component.toml"
    );
}

#[test]
fn cli_json_mode_suppresses_stderr_timer_notes() {
    let temp = TempDir::new().expect("create temp dir for json stderr suppression test");
    let root_str = temp.path().to_str().unwrap();

    TrackerStorage::init_standard(temp.path(), "JsonStderrSuppressionTest").unwrap();
    fs::write(temp.path().join(".tracker/.timer.toml"), "garbage = [")
        .expect("seed corrupt .timer.toml");

    let next_out = run_neb(&["--root", root_str, "--json", "next"], None);
    assert!(
        next_out.status.success(),
        "neb --json next should succeed with corrupt timer: {}",
        String::from_utf8_lossy(&next_out.stderr)
    );
    let next_stdout = String::from_utf8_lossy(&next_out.stdout);
    let next_stderr = String::from_utf8_lossy(&next_out.stderr);
    let _: Value =
        serde_json::from_str(&next_stdout).expect("neb --json next stdout should be valid JSON");
    assert!(
        next_stderr.is_empty(),
        "expected empty stderr for `neb --json next`, got: {next_stderr}"
    );

    let status_out = run_neb(&["--root", root_str, "--json", "timer", "status"], None);
    assert!(
        status_out.status.success(),
        "neb --json timer status should succeed: {}",
        String::from_utf8_lossy(&status_out.stderr)
    );
    let status_stdout = String::from_utf8_lossy(&status_out.stdout);
    let status_stderr = String::from_utf8_lossy(&status_out.stderr);
    let _: Value = serde_json::from_str(&status_stdout)
        .expect("neb --json timer status stdout should be valid JSON");
    assert!(
        status_stderr.is_empty(),
        "expected empty stderr for `neb --json timer status`, got: {status_stderr}"
    );
}

#[test]
fn tui_create_modal_description_wraps_and_supports_newlines() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use nebulous_cli::tui::{render_to_buffer, CreateField, TuiApp};

    let temp = TempDir::new().expect("create temp dir for TUI description wrap test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiDescWrapTest").unwrap();
    let crate_dir = root.join("crates/ui_core");
    fs::create_dir_all(&crate_dir).unwrap();
    storage
        .create_scope(
            Some("pre_production"),
            "ui_core",
            "crates/ui_core",
            vec!["rust".to_string()],
            Some("UI core scope".to_string()),
        )
        .unwrap();

    let mut app = TuiApp::new(storage.clone(), Some(crate_dir)).unwrap();
    app.press_char('b').unwrap(); // Open CreateModal (Bug)
    app.type_text("Multiline description wrap regression")
        .unwrap();

    // Tab through Scope, Stage, Severity -> Description
    app.press_key(KeyCode::Tab).unwrap();
    app.press_key(KeyCode::Tab).unwrap();
    app.press_key(KeyCode::Tab).unwrap();
    app.press_key(KeyCode::Tab).unwrap();
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref c)) = app.modal {
        assert_eq!(c.focused_field, CreateField::Description);
    } else {
        panic!("Expected CreateModal to be open");
    }

    let long_first_line = "First paragraph line that is intentionally longer than ninety characters so it wraps across multiple rows inside the 80x24 modal";
    assert!(long_first_line.len() > 90);
    app.type_text(long_first_line).unwrap();
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT))
        .unwrap();
    app.type_text("Second paragraph line").unwrap();
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT))
        .unwrap();
    app.type_text("Third line").unwrap();

    assert!(
        app.modal.is_some(),
        "Shift+Enter and Alt+Enter in Description must insert newlines without submitting modal"
    );

    let buf = render_to_buffer(&mut app, 80, 24);
    let rows: Vec<String> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol())
                .collect::<String>()
        })
        .collect();

    let second_row = rows
        .iter()
        .position(|r| r.contains("Second paragraph line"))
        .expect("expected 'Second paragraph line' to be visible in 80x24 modal buffer");
    let third_row = rows
        .iter()
        .position(|r| r.contains("Third line"))
        .expect("expected 'Third line' to be visible in 80x24 modal buffer");
    assert_ne!(
        second_row, third_row,
        "Second paragraph line and Third line must render on distinct rows"
    );
    assert!(
        third_row > second_row,
        "Third line (row {third_row}) must appear below Second paragraph line (row {second_row})"
    );
    assert!(
        rows[..second_row]
            .iter()
            .any(|r| r.contains("wraps across multiple rows") || r.contains("80x24 modal")),
        "Wrapped tail of the long first line must remain visible above the second paragraph"
    );

    // Also verify Ctrl+J inserts a newline and vertically scrolls so the bottom line stays visible
    app.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL))
        .unwrap();
    app.type_text("Fourth line via Ctrl+J").unwrap();
    assert!(
        app.modal.is_some(),
        "Ctrl+J in Description must insert a newline without submitting modal"
    );
    let scrolled_buf = render_to_buffer(&mut app, 80, 24);
    let scrolled_rows: Vec<String> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| scrolled_buf.cell((x, y)).unwrap().symbol())
                .collect::<String>()
        })
        .collect();
    assert!(
        scrolled_rows
            .iter()
            .any(|r| r.contains("Fourth line via Ctrl+J")),
        "Description box must scroll vertically so the newest bottom line stays visible"
    );

    // Plain Enter submits the modal and persists newlines to desc.md
    app.press_key(KeyCode::Enter).unwrap();
    assert!(
        app.modal.is_none(),
        "Plain Enter must submit the CreateModal"
    );
    let created = app
        .items
        .iter()
        .find(|i| i.title == "Multiline description wrap regression")
        .expect("created bug must appear in TUI item list");
    let desc_path = root
        .join(".tracker/phases")
        .join(&created.phase_id)
        .join("domains")
        .join(&created.scope_id)
        .join("items")
        .join(&created.id)
        .join("desc.md");
    let desc_content = fs::read_to_string(&desc_path).expect("desc.md should be written");
    assert!(
        desc_content.contains(&format!(
            "{long_first_line}\nSecond paragraph line\nThird line\nFourth line via Ctrl+J"
        )),
        "saved desc.md must preserve explicit '\\n' line breaks, got:\n{desc_content}"
    );
}

#[test]
fn tui_create_modal_severity_highlights_without_shifting() {
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::{render_to_buffer, CreateField, TuiApp};

    let temp = TempDir::new().expect("create temp dir for TUI severity highlight test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiSeverityHighlightTest").unwrap();
    let crate_dir = root.join("crates/ui_core");
    fs::create_dir_all(&crate_dir).unwrap();
    storage
        .create_scope(
            Some("pre_production"),
            "ui_core",
            "crates/ui_core",
            vec!["rust".to_string()],
            Some("UI core scope".to_string()),
        )
        .unwrap();

    let mut app = TuiApp::new(storage, Some(crate_dir)).unwrap();
    app.press_char('b').unwrap(); // Open CreateModal
    app.press_key(KeyCode::Tab).unwrap(); // Scope
    app.press_key(KeyCode::Tab).unwrap(); // Stage
    app.press_key(KeyCode::Tab).unwrap(); // Severity
    if let Some(nebulous_cli::tui::ActiveModal::Create(ref c)) = app.modal {
        assert_eq!(c.focused_field, CreateField::Severity);
    } else {
        panic!("Expected CreateModal to be open");
    }

    let labels = ["[1] low", "[2] medium", "[3] high", "[4] critical"];

    let inspect = |app: &mut TuiApp, active_idx: usize| -> [(u16, u16); 4] {
        let buf = render_to_buffer(app, 80, 24);
        let mut positions = [(0u16, 0u16); 4];
        let mut styles = Vec::with_capacity(4);
        for (i, label) in labels.iter().enumerate() {
            let mut found = None;
            for y in 0..24u16 {
                let row: String = (0..80u16)
                    .map(|x| buf.cell((x, y)).unwrap().symbol())
                    .collect();
                if let Some(byte_col) = row.find(label) {
                    let x = row[..byte_col].chars().count() as u16;
                    found = Some((x, y));
                    break;
                }
            }
            let (x, y) = found.unwrap_or_else(|| {
                panic!("Expected severity option '{label}' in 80x24 buffer");
            });
            positions[i] = (x, y);
            let cell = buf.cell((x, y)).unwrap();
            styles.push((cell.fg, cell.bg, cell.modifier));
        }

        let active_style = styles[active_idx];
        for (i, st) in styles.iter().enumerate() {
            if i != active_idx {
                assert_ne!(
                    active_style, *st,
                    "Active severity '{}' style {:?} must differ from inactive '{}' style {:?}",
                    labels[active_idx], active_style, labels[i], st
                );
            }
        }
        positions
    };

    // Select 1..4 directly via number keys
    app.press_char('1').unwrap();
    let baseline = inspect(&mut app, 0);

    app.press_char('2').unwrap();
    assert_eq!(inspect(&mut app, 1), baseline);

    app.press_char('3').unwrap();
    assert_eq!(inspect(&mut app, 2), baseline);

    app.press_char('4').unwrap();
    assert_eq!(inspect(&mut app, 3), baseline);

    // Cycle via KeyCode::Right (Critical -> Low -> Medium -> High -> Critical)
    app.press_key(KeyCode::Right).unwrap();
    assert_eq!(inspect(&mut app, 0), baseline);

    app.press_key(KeyCode::Right).unwrap();
    assert_eq!(inspect(&mut app, 1), baseline);

    app.press_key(KeyCode::Right).unwrap();
    assert_eq!(inspect(&mut app, 2), baseline);

    app.press_key(KeyCode::Right).unwrap();
    assert_eq!(inspect(&mut app, 3), baseline);
}

#[test]
fn tui_dynamic_custom_phase_navigation_and_move() {
    use backend_core::{CreateItemInput, ItemType};
    use nebulous_cli::tui::{render_to_string, TuiApp};

    let temp = TempDir::new().expect("create temp dir for dynamic phase TUI test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiDynamicPhaseTest").unwrap();
    storage
        .create_phase("04_qa", "QA Review", false)
        .expect("create custom 4th phase");
    let (_, created) = storage
        .create_item(CreateItemInput {
            phase_id: Some("pre_production".to_string()),
            scope_id: Some("inbox".to_string()),
            severity: Severity::High,
            ..CreateItemInput::new(ItemType::Bug, "Move into custom QA phase")
        })
        .unwrap();
    let item_id = created.manifest.item.id;

    let mut app = TuiApp::new(storage, None).unwrap();
    let rendered = render_to_string(&mut app, 80, 24);
    assert!(
        rendered.contains("[4] QA Review"),
        "stage bar at 80x24 must include '[4] QA Review', got:\n{rendered}"
    );

    // Press '4' to switch to the custom 4th phase
    app.press_char('4').unwrap();
    assert_eq!(app.active_stage, "04_qa");

    // Switch back to stage 1, open MoveModal ('m'), and move item into stage 4 ('4')
    app.press_char('1').unwrap();
    assert_eq!(app.active_stage, "pre_production");
    app.press_char('m').unwrap();
    let move_modal_rendered = render_to_string(&mut app, 80, 24);
    assert!(
        move_modal_rendered.contains("[4] QA Review (04_qa)"),
        "MoveModal must display custom phase '[4] QA Review (04_qa)', got:\n{move_modal_rendered}"
    );

    app.press_char('4').unwrap();
    assert!(
        app.modal.is_none(),
        "MoveModal must close after pressing '4'"
    );
    assert_eq!(app.active_stage, "04_qa");
    assert!(
        app.items
            .iter()
            .any(|row| row.id == item_id && row.phase_id == "04_qa"),
        "item {item_id} must move into custom phase '04_qa'"
    );
}

#[test]
fn tui_hash_id_column_and_close_modal_unicode_width() {
    use backend_core::models::project::IdScheme;
    use backend_core::{CreateItemInput, ItemType};
    use nebulous_cli::tui::{locked_centered_rect, render_to_buffer, TuiApp};
    use ratatui::layout::Rect;

    let temp = TempDir::new().expect("create temp dir for hash ID and Unicode CloseModal test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiHashUnicodeTest").unwrap();
    let mut project = storage.read_project().unwrap();
    project.project.id_scheme = IdScheme::Hash;
    storage.write_project(&project).unwrap();

    // 48 double-width CJK characters (96 display columns)
    let cjk_title = "日本語テスト確認用の長いタイトル".repeat(3);
    assert!(cjk_title.chars().count() >= 40);

    let (_, created) = storage
        .create_item(CreateItemInput {
            phase_id: Some("pre_production".to_string()),
            scope_id: Some("inbox".to_string()),
            severity: Severity::High,
            ..CreateItemInput::new(ItemType::Feature, cjk_title)
        })
        .unwrap();
    let item_id = created.manifest.item.id;
    assert_eq!(
        item_id.len(),
        11,
        "hash feature ID must be 11 chars (FEAT-XXXXXX), got {item_id}"
    );

    let mut app = TuiApp::new(storage, None).unwrap();
    let main_buf = render_to_buffer(&mut app, 80, 24);
    let main_rows: Vec<String> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| main_buf.cell((x, y)).unwrap().symbol())
                .collect::<String>()
        })
        .collect();
    assert!(
        main_rows.iter().any(|r| r.contains(&item_id)),
        "11-char hash ID '{item_id}' must render completely without clipping at 80x24:\n{}",
        main_rows.join("\n")
    );

    // Open CloseModal ('d') and verify Unicode summary never overflows the right-hand border
    app.press_char('d').unwrap();
    assert!(app.modal.is_some(), "CloseModal must be open");
    let close_buf = render_to_buffer(&mut app, 80, 24);
    let modal_rect = locked_centered_rect(62, 14, 74, Rect::new(0, 0, 80, 24));
    let left_x = modal_rect.x;
    let right_x = modal_rect.x + modal_rect.width - 1;
    for y in (modal_rect.y + 1)..(modal_rect.y + modal_rect.height - 1) {
        let left_sym = close_buf.cell((left_x, y)).unwrap().symbol();
        let right_sym = close_buf.cell((right_x, y)).unwrap().symbol();
        assert_eq!(
            left_sym, "│",
            "expected intact left modal border '│' at ({left_x}, {y}), got '{left_sym}'"
        );
        assert_eq!(
            right_sym, "│",
            "expected intact right modal border '│' at ({right_x}, {y}), got '{right_sym}'"
        );
    }
}

#[test]
fn tui_scope_navigation_and_filter_avoid_disk_reload() {
    use backend_core::{CreateItemInput, ItemType};
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::{PaneFocus, TuiApp};

    let temp = TempDir::new().expect("create temp dir for in-memory scope/filter test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiInMemoryTest").unwrap();
    storage
        .create_scope(
            Some("pre_production"),
            "alpha",
            "crates/alpha",
            vec!["rust".to_string()],
            None,
        )
        .unwrap();
    storage
        .create_scope(
            Some("pre_production"),
            "beta",
            "crates/beta",
            vec!["rust".to_string()],
            None,
        )
        .unwrap();

    let (loc_alpha, _) = storage
        .create_item(CreateItemInput {
            phase_id: Some("pre_production".to_string()),
            scope_id: Some("alpha".to_string()),
            severity: Severity::High,
            ..CreateItemInput::new(ItemType::Bug, "Alpha memory bug")
        })
        .unwrap();
    let (loc_beta, _) = storage
        .create_item(CreateItemInput {
            phase_id: Some("pre_production".to_string()),
            scope_id: Some("beta".to_string()),
            severity: Severity::Medium,
            ..CreateItemInput::new(ItemType::Task, "Beta memory task")
        })
        .unwrap();

    let mut app = TuiApp::new(storage, None).unwrap();
    assert_eq!(app.items.len(), 2);

    // Corrupt alpha item.toml and remove beta item.toml on disk without pressing 'r'
    let alpha_toml = root
        .join(".tracker/phases")
        .join(&loc_alpha.phase_id)
        .join("domains")
        .join(&loc_alpha.scope_id)
        .join("items")
        .join(&loc_alpha.stub.id)
        .join("item.toml");
    fs::write(&alpha_toml, "{{{ corrupted toml").unwrap();

    let beta_toml = root
        .join(".tracker/phases")
        .join(&loc_beta.phase_id)
        .join("domains")
        .join(&loc_beta.scope_id)
        .join("items")
        .join(&loc_beta.stub.id)
        .join("item.toml");
    fs::remove_file(&beta_toml).unwrap();

    // Move Scopes cursor (Down) across all scopes purely from memory without reloading disk
    app.focus = PaneFocus::Scopes;
    let mut seen_alpha = false;
    let mut seen_beta = false;
    for _ in 0..app.scopes.len() {
        app.press_key(KeyCode::Down).unwrap();
        let current_scope = app.scopes[app.selected_scope_idx].scope_id.as_deref();
        if current_scope == Some("alpha") {
            assert_eq!(app.items.len(), 1);
            assert_eq!(app.items[0].id, loc_alpha.stub.id);
            seen_alpha = true;
        } else if current_scope == Some("beta") {
            assert_eq!(app.items.len(), 1);
            assert_eq!(app.items[0].id, loc_beta.stub.id);
            seen_beta = true;
        }
    }
    assert!(
        seen_alpha,
        "scope navigation must visit 'alpha' from memory"
    );
    assert!(seen_beta, "scope navigation must visit 'beta' from memory");
    assert_eq!(
        app.selected_scope_idx, 0,
        "cycling through all scopes must wrap back to ALL SCOPES"
    );
    assert_eq!(app.items.len(), 2);

    // Move Up once then Down once to verify move_selection_up also works purely in memory
    app.press_key(KeyCode::Up).unwrap();
    assert_ne!(app.selected_scope_idx, 0);
    app.press_key(KeyCode::Down).unwrap();
    assert_eq!(app.selected_scope_idx, 0);
    assert_eq!(app.items.len(), 2);

    app.press_char('/').unwrap();
    app.type_text("Alpha").unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert_eq!(app.items.len(), 1);
    assert_eq!(app.items[0].id, loc_alpha.stub.id);
}

#[test]
fn tui_jump_whats_next_clears_hiding_filter_and_surfaces_errors() {
    use backend_core::{CreateItemInput, ItemType};
    use crossterm::event::KeyCode;
    use nebulous_cli::tui::TuiApp;

    let temp = TempDir::new().expect("create temp dir for What's Next jump & error surfacing test");
    let root = temp.path();

    let storage = TrackerStorage::init_standard(root, "TuiJumpErrorTest").unwrap();
    let (loc, _) = storage
        .create_item(CreateItemInput {
            phase_id: Some("pre_production".to_string()),
            scope_id: Some("inbox".to_string()),
            severity: Severity::Critical,
            ..CreateItemInput::new(ItemType::Bug, "Top priority blocker")
        })
        .unwrap();
    let item_id = loc.stub.id.clone();

    let mut app = TuiApp::new(storage, None).unwrap();
    assert_eq!(app.items.len(), 1);

    // Apply a non-matching filter so the recommended item is hidden
    app.press_char('/').unwrap();
    app.type_text("zzz_no_match").unwrap();
    app.press_key(KeyCode::Enter).unwrap();
    assert!(
        app.items.is_empty(),
        "non-matching filter must hide all items"
    );

    // Trigger What's Next jump ('n'): filter must be cleared and recommended item selected
    app.press_char('n').unwrap();
    assert!(
        app.filter_query.is_empty(),
        "What's Next jump must clear a hiding filter"
    );
    assert_eq!(app.items.len(), 1);
    assert_eq!(app.items[app.selected_item_idx].id, item_id);

    // Corrupt item.toml on disk and verify action_copy_context ('c') and action_start_work ('s')
    // surface the actual backend error instead of silently ignoring or misreporting it
    let item_toml = root
        .join(".tracker/phases")
        .join(&loc.phase_id)
        .join("domains")
        .join(&loc.scope_id)
        .join("items")
        .join(&item_id)
        .join("item.toml");
    fs::write(&item_toml, "{{{ invalid toml").unwrap();

    app.press_char('c').unwrap();
    let copy_msg = app
        .status_message
        .as_deref()
        .expect("copy context error must populate status_message");
    assert!(
        copy_msg.contains("Failed to export context"),
        "expected copy context error in status_message, got: {copy_msg}"
    );

    app.press_char('s').unwrap();
    let start_msg = app
        .status_message
        .as_deref()
        .expect("start work error must populate status_message");
    assert!(
        start_msg.contains("Failed to start work"),
        "expected real backend error in status_message, got: {start_msg}"
    );
}

#[test]
fn tui_stage_timer_bar_uses_tight_layout_and_dynamic_move_hint() {
    use backend_core::time::format_timestamp;
    use backend_core::{ActiveTimer, CreateItemInput, ItemType, TimerStatus};
    use jiff::{SignedDuration, Timestamp};
    use nebulous_cli::tui::{render_to_string, TuiApp};

    // 1 & 2: Active timer at 80x24 falls through to `tight` layout so both stages and `⏱` render,
    // and default footer at 120x24 includes `[r]` and `Reload`.
    let temp = TempDir::new().expect("create temp dir for TUI tight stage/timer & footer test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiTightBarTest").unwrap();
    let mut app = TuiApp::new(storage, None).unwrap();

    let started_at = format_timestamp(Timestamp::now() - SignedDuration::from_mins(120));
    app.active_timer = Some(TimerStatus {
        timer: ActiveTimer::new(
            "BUG-0001",
            Some("pre_production".to_string()),
            Some("inbox".to_string()),
            started_at,
        ),
        elapsed_minutes: 120,
        elapsed_seconds: 120 * 60,
    });
    app.status_message = None;

    let rendered_80 = render_to_string(&mut app, 80, 24);
    assert!(
        rendered_80.contains("[1] Pre-Production")
            && rendered_80.contains("[2] Production")
            && rendered_80.contains("[3] Post-Production")
            && rendered_80.contains('⏱'),
        "stage/timer bar at 80x24 must render both stage indicators and active timer, got:\n{rendered_80}"
    );

    let rendered_120 = render_to_string(&mut app, 120, 24);
    let footer_line = rendered_120.lines().last().unwrap_or("");
    assert!(
        footer_line.contains("[r]")
            && footer_line.contains("Reload")
            && footer_line.contains("[/]")
            && footer_line.contains("Filter")
            && footer_line.contains("[q]")
            && footer_line.contains("Quit"),
        "default footer at 120x24 must contain '[r]', 'Reload', '[/]', 'Filter', '[q]', and 'Quit', got: {footer_line}"
    );

    // 3: On a 2-stage project, MoveModal hint advertises `[1/2]` and not `[1/2/3]`.
    let temp_two = TempDir::new().expect("create temp dir for 2-stage MoveModal test");
    let two_stage_storage =
        TrackerStorage::init(temp_two.path(), "TwoStageTest", "01_alpha", "Alpha").unwrap();
    two_stage_storage
        .create_phase("02_beta", "Beta", false)
        .expect("create second stage");
    two_stage_storage
        .create_item(CreateItemInput {
            phase_id: Some("01_alpha".to_string()),
            scope_id: Some("inbox".to_string()),
            severity: Severity::Medium,
            ..CreateItemInput::new(ItemType::Task, "Two-stage move hint test item")
        })
        .unwrap();

    let mut two_stage_app = TuiApp::new(two_stage_storage, None).unwrap();
    two_stage_app.press_char('m').unwrap();
    let rendered_move = render_to_string(&mut two_stage_app, 80, 24);
    let modal_hint_line = rendered_move
        .lines()
        .find(|line| line.contains("or [Enter] to Move"))
        .expect("MoveModal must render shortcut hint line");
    assert!(
        modal_hint_line.contains("[1/2]"),
        "2-stage MoveModal hint must contain '[1/2]', got: {modal_hint_line}"
    );
    assert!(
        !modal_hint_line.contains("[1/2/3]"),
        "2-stage MoveModal hint must not contain '[1/2/3]', got: {modal_hint_line}"
    );
}

#[test]
fn tui_default_footer_fits_120_and_64_cols_without_clipping_quit() {
    use nebulous_cli::tui::{render_to_string, TuiApp};

    let temp = TempDir::new().expect("create temp dir for TUI footer width regression test");
    let storage = TrackerStorage::init_standard(temp.path(), "TuiFooterWidthTest").unwrap();
    let mut app = TuiApp::new(storage, None).unwrap();
    app.status_message = None;

    // Wide terminal (>= 131 cols): full 13-entry legend.
    let rendered_135 = render_to_string(&mut app, 135, 24);
    let footer_135 = rendered_135.lines().last().unwrap_or("");
    for expected in [
        "[1/2/3] Stage",
        "[c] Context",
        "[i] Ingest",
        "[r] Reload",
        "[/] Filter",
        "[q] Quit",
    ] {
        assert!(
            footer_135.contains(expected),
            "default footer at 135x24 must contain '{expected}', got: {footer_135}"
        );
    }
    assert!(
        footer_135.trim_end().ends_with("[q] Quit"),
        "default footer at 135x24 must end with '[q] Quit', got: {footer_135}"
    );

    // Standard 120-col terminal: compact single-line legend with [q] Quit unclipped.
    let rendered_120 = render_to_string(&mut app, 120, 24);
    let footer_120 = rendered_120.lines().last().unwrap_or("");
    for expected in ["[t] Task", "[r] Reload", "[/] Filter", "[q] Quit"] {
        assert!(
            footer_120.contains(expected),
            "default footer at 120x24 must contain '{expected}', got: {footer_120}"
        );
    }
    assert!(
        footer_120.trim_end().ends_with("[q] Quit"),
        "default footer at 120x24 must end with '[q] Quit' without clipping, got: {footer_120}"
    );

    // Narrow 64-col minimum viewport: whole entries only + trailing [q] Quit unclipped.
    let rendered_64 = render_to_string(&mut app, 64, 24);
    let footer_64 = rendered_64.lines().last().unwrap_or("");
    let trimmed_64 = footer_64.trim_end();
    assert!(
        trimmed_64.len() <= 64,
        "default footer at 64x24 must fit within 64 columns, got len {}: {footer_64}",
        trimmed_64.len()
    );
    assert!(
        trimmed_64.contains("[q] Quit") && trimmed_64.ends_with("[q] Quit"),
        "default footer at 64x24 must contain and end with '[q] Quit', got: {footer_64}"
    );
    let prefix_before_quit = trimmed_64
        .strip_suffix("[q] Quit")
        .expect("64-col footer ends with '[q] Quit'")
        .trim();
    assert!(
        !prefix_before_quit.is_empty(),
        "default footer at 64x24 should retain leading whole entries before '[q] Quit', got: {footer_64}"
    );
    // Verify no mid-word truncation occurred by confirming the rendered line is a concatenation of whole known entries.
    let known_entries = [
        "[1/2/3]",
        "[b] Bug",
        "[f] Feat",
        "[t] Task",
        "[s] Start",
        "[d] Done",
        "[m] Move",
        "[c] Ctx",
        "[i] Ing",
        "[n] Next",
        "[r] Reload",
        "[/] Filter",
        "[q] Quit",
    ];
    let mut remainder = trimmed_64.trim_start();
    while !remainder.is_empty() {
        let matched = known_entries
            .iter()
            .find_map(|entry| remainder.strip_prefix(entry));
        let rest = matched.unwrap_or_else(|| {
            panic!(
                "default footer at 64x24 contained truncated or unknown entry at '{remainder}', full line: {footer_64}"
            )
        });
        remainder = rest.trim_start();
    }
}

#[test]
fn tui_status_footer_keeps_quit_unclipped_and_stage_hints_are_dynamic() {
    use nebulous_cli::tui::{render_to_string, TuiApp};
    use unicode_width::UnicodeWidthStr;

    // 1. Standard 3-stage project: short, long (>90 chars), and long [REQUIRED FIELD LOCK] messages at 120x24 and 64x24.
    let temp_std = TempDir::new().expect("create temp dir for status footer responsiveness test");
    let std_storage =
        TrackerStorage::init_standard(temp_std.path(), "TuiStatusFooterTest").unwrap();
    let mut std_app = TuiApp::new(std_storage, None).unwrap();

    let status_cases = [
        ("short", "Loaded tracker"),
        (
            "long",
            "Synchronized 42 tracker items across pre_production, production, and post_production without any merge conflicts",
        ),
        (
            "long_lock",
            "[REQUIRED FIELD LOCK] Fix summary is required before closing this item and must describe the verified root cause",
        ),
    ];
    let known_status_hints = [
        "[1/2/3] Stage",
        "[b] Bug",
        "[f] Feat",
        "[t] Task",
        "[s] Start",
        "[d] Done",
        "[m] Move",
        "[q] Quit",
    ];

    for (label, msg) in status_cases {
        std_app.status_message = Some(msg.to_string());
        for width in [120u16, 64u16] {
            let rendered = render_to_string(&mut std_app, width, 24);
            let footer_line = rendered.lines().last().unwrap_or("");
            let trimmed = footer_line.trim_end();
            assert!(
                trimmed.width() <= width as usize,
                "status footer ({label}) at {width}x24 exceeded width: display_width={} line={footer_line}",
                trimmed.width()
            );
            assert!(
                trimmed.contains("STATUS:"),
                "status footer ({label}) at {width}x24 must contain 'STATUS:', got: {footer_line}"
            );
            assert!(
                trimmed.ends_with("[q] Quit"),
                "status footer ({label}) at {width}x24 must end with '[q] Quit' unclipped, got: {footer_line}"
            );
            if msg.contains("[REQUIRED FIELD LOCK]") {
                assert!(
                    trimmed.contains("[REQUIRED FIELD LOCK]"),
                    "status footer ({label}) at {width}x24 must preserve '[REQUIRED FIELD LOCK]', got: {footer_line}"
                );
            }

            let (_, hints_part) = trimmed.rsplit_once('│').unwrap_or_else(|| {
                panic!(
                    "status footer ({label}) at {width}x24 must contain '│' separator, got: {footer_line}"
                )
            });
            let mut remainder = hints_part.trim_start();
            assert!(
                !remainder.is_empty(),
                "status footer ({label}) at {width}x24 must have trailing hints after '│', got: {footer_line}"
            );
            while !remainder.is_empty() {
                let matched = known_status_hints
                    .iter()
                    .find_map(|entry| remainder.strip_prefix(entry));
                let rest = matched.unwrap_or_else(|| {
                    panic!(
                        "status footer ({label}) at {width}x24 contained truncated or unknown hint at '{remainder}', full line: {footer_line}"
                    )
                });
                remainder = rest.trim_start();
            }
        }
    }

    // 2. 2-stage project (01_alpha, 02_beta): dynamic [1/2] in default footer, status footer, and details empty-state.
    let temp_two = TempDir::new().expect("create temp dir for 2-stage dynamic hint test");
    let two_storage =
        TrackerStorage::init(temp_two.path(), "TwoStageHints", "01_alpha", "Alpha").unwrap();
    two_storage
        .create_phase("02_beta", "Beta", false)
        .expect("create second stage");
    let mut two_app = TuiApp::new(two_storage, None).unwrap();

    two_app.status_message = None;
    for width in [135u16, 120u16] {
        let rendered = render_to_string(&mut two_app, width, 24);
        let footer = rendered.lines().last().unwrap_or("");
        assert!(
            footer.contains("[1/2]") && !footer.contains("[1/2/3]"),
            "2-stage default footer at {width}x24 must show '[1/2]' and not '[1/2/3]', got: {footer}"
        );
        let lines: Vec<&str> = rendered.lines().collect();
        let empty_idx = lines
            .iter()
            .position(|line| line.contains("Press [b] Bug"))
            .unwrap_or_else(|| {
                panic!(
                    "2-stage empty state at {width}x24 must render stage switch hint:\n{rendered}"
                )
            });
        let empty_block = lines[empty_idx..(empty_idx + 2).min(lines.len())].join("\n");
        assert!(
            empty_block.contains("[1/2]") && !rendered.contains("[1/2/3]"),
            "2-stage empty state at {width}x24 must show '[1/2]' and not '[1/2/3]', got:\n{rendered}"
        );
    }

    two_app.status_message = Some("Saved".to_string());
    let rendered_two_status = render_to_string(&mut two_app, 135, 24);
    let two_status_footer = rendered_two_status.lines().last().unwrap_or("");
    assert!(
        two_status_footer.contains("[1/2]") && !two_status_footer.contains("[1/2/3]"),
        "2-stage status footer at 135x24 must show '[1/2]' and not '[1/2/3]', got: {two_status_footer}"
    );

    // 3. 4-stage project: dynamic [1-4] in default footer at 135x24.
    let temp_four = TempDir::new().expect("create temp dir for 4-stage dynamic hint test");
    let four_storage =
        TrackerStorage::init(temp_four.path(), "FourStageHints", "01_alpha", "Alpha").unwrap();
    four_storage
        .create_phase("02_beta", "Beta", false)
        .expect("create second stage");
    four_storage
        .create_phase("03_gamma", "Gamma", false)
        .expect("create third stage");
    four_storage
        .create_phase("04_delta", "Delta", false)
        .expect("create fourth stage");
    let mut four_app = TuiApp::new(four_storage, None).unwrap();
    four_app.status_message = None;

    let rendered_four = render_to_string(&mut four_app, 135, 24);
    let four_footer = rendered_four.lines().last().unwrap_or("");
    assert!(
        four_footer.contains("[1-4]") && !four_footer.contains("[1/2/3]"),
        "4-stage default footer at 135x24 must show '[1-4]' and not '[1/2/3]', got: {four_footer}"
    );
}

#[test]
fn stage_complete_previous_marks_superseded_stage_completed_and_rejects_list_mode() {
    let temp = TempDir::new().expect("create temp dir for stage --complete-previous test");
    let root_str = temp.path().to_str().unwrap();

    let init_json = run_neb_json(
        &["--root", root_str, "init", "--name", "StageCompleteTest"],
        None,
    );
    assert_eq!(init_json["active_phase"], "pre_production");

    // 1. JSON mode: advance pre_production -> production with --complete-previous
    let prod_json = run_neb_json(
        &["--root", root_str, "stage", "prod", "--complete-previous"],
        None,
    );
    assert_eq!(prod_json["active_phase"], "production");
    assert_eq!(prod_json["previous_phase"], "pre_production");
    assert_eq!(prod_json["completed_previous_phase"], "pre_production");

    let list_after_prod = run_neb_json(&["--root", root_str, "stage"], None);
    let phases_after_prod = list_after_prod["phases"].as_array().unwrap();
    let pre_status = phases_after_prod
        .iter()
        .find(|p| p["id"] == "pre_production")
        .expect("pre_production entry")["status"]
        .as_str()
        .unwrap();
    let prod_status = phases_after_prod
        .iter()
        .find(|p| p["id"] == "production")
        .expect("production entry")["status"]
        .as_str()
        .unwrap();
    assert_eq!(pre_status, "completed");
    assert_eq!(prod_status, "in_progress");

    // 2. Text mode: advance production -> post_production with --complete-previous
    let post_text = run_neb_ok(
        &["--root", root_str, "stage", "post", "--complete-previous"],
        None,
    );
    assert!(
        post_text.contains("marked 'production' completed"),
        "expected text output to report completed previous stage, got: {post_text}"
    );

    let list_after_post = run_neb_json(&["--root", root_str, "stage"], None);
    assert_eq!(list_after_post["active_phase"], "post_production");
    let phases_after_post = list_after_post["phases"].as_array().unwrap();
    let prod_status_after = phases_after_post
        .iter()
        .find(|p| p["id"] == "production")
        .expect("production entry")["status"]
        .as_str()
        .unwrap();
    assert_eq!(prod_status_after, "completed");

    // 3. Reject --complete-previous in list mode (no target stage) without mutating active_phase
    let invalid_out = run_neb(&["--root", root_str, "stage", "--complete-previous"], None);
    assert!(
        !invalid_out.status.success(),
        "expected `neb stage --complete-previous` without target stage to fail"
    );
    let stderr = String::from_utf8_lossy(&invalid_out.stderr);
    assert!(
        stderr.contains("--complete-previous requires a target stage"),
        "expected validation error in stderr, got: {stderr}"
    );

    let list_after_invalid = run_neb_json(&["--root", root_str, "stage"], None);
    assert_eq!(list_after_invalid["active_phase"], "post_production");
}
