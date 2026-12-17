use std::fs;
use std::io::Cursor;

use backend_core::{
    register_project_in, CreateItemInput, ItemType, McpServer, TrackerError, TrackerStorage,
    DEFAULT_MCP_PROTOCOL_VERSION, MAX_MCP_MESSAGE_BYTES, SUPPORTED_MCP_PROTOCOL_VERSIONS,
};
use serde_json::Value;

const PING: &str = r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#;

fn serve(input: Vec<u8>) -> String {
    let mut server = McpServer::new(None);
    let mut output = Vec::new();
    server
        .serve_io(Cursor::new(input), &mut output)
        .expect("serve_io should succeed");
    String::from_utf8(output).expect("server output should be valid UTF-8")
}

fn framed(body: &str) -> Vec<u8> {
    format!("Content-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

fn framed_bodies(out: &str) -> Vec<Value> {
    let mut bodies = Vec::new();
    let mut rest = out;
    while !rest.is_empty() {
        let after_prefix = rest
            .strip_prefix("Content-Length: ")
            .expect("framed output must start with Content-Length header");
        let (len_str, after_header) = after_prefix
            .split_once("\r\n\r\n")
            .expect("framed output must contain header separator");
        let len: usize = len_str.trim().parse().expect("valid Content-Length usize");
        let body = &after_header[..len];
        bodies.push(serde_json::from_str(body).expect("valid JSON-RPC response body"));
        rest = &after_header[len..];
    }
    bodies
}

#[test]
fn oversized_content_length_is_rejected_without_allocating() {
    let out = serve(b"Content-Length: 1073741824\r\n\r\n".to_vec());
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["id"], Value::Null);
    assert_eq!(replies[0]["error"]["code"], -32600);
    let message = replies[0]["error"]["message"]
        .as_str()
        .expect("error message string");
    assert!(
        message.contains("exceeds"),
        "expected error message to mention 'exceeds', got: {message}"
    );
}

#[test]
fn invalid_content_length_is_rejected_and_serving_continues() {
    let mut input = b"Content-Length: abc\r\n\r\n".to_vec();
    input.extend_from_slice(&framed(PING));

    let out = serve(input);
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 2);
    assert_eq!(replies[0]["id"], Value::Null);
    assert_eq!(replies[0]["error"]["code"], -32600);
    assert_eq!(replies[1]["id"], 7);
    assert!(replies[1].get("error").is_none());
}

#[test]
fn headers_are_accepted_in_any_order() {
    let input = format!(
        "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: {}\r\n\r\n{PING}",
        PING.len()
    )
    .into_bytes();

    let out = serve(input);
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["id"], 7);
    assert!(replies[0].get("error").is_none());
}

#[test]
fn overlong_line_is_rejected_and_the_next_line_is_served() {
    let mut input = vec![b'x'; MAX_MCP_MESSAGE_BYTES + 1];
    input.push(b'\n');
    input.extend_from_slice(PING.as_bytes());
    input.push(b'\n');

    let out = serve(input);
    let lines: Vec<Value> = out
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSON line reply"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["id"], Value::Null);
    assert_eq!(lines[0]["error"]["code"], -32600);
    assert_eq!(lines[1]["id"], 7);
    assert!(lines[1].get("error").is_none());
}

#[test]
fn non_content_length_header_lines_are_ignored() {
    let input = format!("Content-Length: {}\r\nbogus\r\n\r\n{PING}", PING.len()).into_bytes();

    let out = serve(input);
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["id"], 7);
    assert!(replies[0].get("error").is_none());
}

#[test]
fn truncated_header_without_terminator_emits_invalid_request_and_does_not_crash() {
    let out = serve(b"Content-Length: 42\r\n".to_vec());
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["id"], Value::Null);
    assert_eq!(replies[0]["error"]["code"], -32600);
    let message = replies[0]["error"]["message"]
        .as_str()
        .expect("error message string");
    assert!(
        message.contains("EOF") || message.contains("truncated"),
        "expected error message to mention truncated/EOF header, got: {message}"
    );
}

#[test]
fn truncated_body_emits_invalid_request_and_does_not_crash() {
    let out = serve(b"Content-Length: 50\r\n\r\n{\"jsonrpc\":\"2.0\"".to_vec());
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["id"], Value::Null);
    assert_eq!(replies[0]["error"]["code"], -32600);
    let message = replies[0]["error"]["message"]
        .as_str()
        .expect("error message string");
    assert!(
        message.contains("EOF") || message.contains("truncated"),
        "expected error message to mention truncated/EOF body, got: {message}"
    );
}

#[test]
fn valid_message_followed_by_truncated_frame_serves_first_and_rejects_second() {
    let mut input = framed(PING);
    input.extend_from_slice(b"Content-Length: 50\r\n\r\n{\"jsonrpc\":\"2.0\"");

    let out = serve(input);
    let replies = framed_bodies(&out);
    assert_eq!(replies.len(), 2);
    assert_eq!(replies[0]["id"], 7);
    assert!(replies[0].get("error").is_none());
    assert_eq!(replies[1]["id"], Value::Null);
    assert_eq!(replies[1]["error"]["code"], -32600);
}

fn reply(raw: &str) -> Option<Value> {
    McpServer::new(None)
        .handle_raw_message(raw)
        .map(|out| serde_json::from_str(&out).expect("reply should be valid JSON"))
}

#[test]
fn idless_requests_get_no_reply() {
    assert_eq!(reply(r#"{"jsonrpc":"2.0","method":"ping"}"#), None);
    assert_eq!(
        reply(r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"no_such_tool"}}"#),
        None
    );
    assert_eq!(
        reply(r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#),
        None
    );
}

#[test]
fn notification_only_batch_gets_no_reply() {
    assert_eq!(
        reply(
            r#"[{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","method":"ping"}]"#
        ),
        None
    );
}

#[test]
fn mixed_batch_replies_only_to_requests_with_id() {
    let out =
        reply(r#"[{"jsonrpc":"2.0","method":"ping"},{"jsonrpc":"2.0","id":"a","method":"ping"}]"#)
            .expect("expected batch reply");
    let arr = out.as_array().expect("batch reply should be an array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "a");
    assert!(arr[0].get("error").is_none());
}

#[test]
fn invalid_request_keeps_readable_id() {
    let r1 = reply(r#"{"jsonrpc":"2.0","id":9}"#).expect("expected error reply");
    assert_eq!(r1["error"]["code"], -32600);
    assert_eq!(r1["id"], 9);

    let r2 = reply(r#"{"jsonrpc":"2.0","id":"x","method":5}"#).expect("expected error reply");
    assert_eq!(r2["error"]["code"], -32600);
    assert_eq!(r2["id"], "x");

    let r3 = reply(r#"{"jsonrpc":"2.0","method":5}"#).expect("expected error reply");
    assert_eq!(r3["error"]["code"], -32600);
    assert_eq!(r3["id"], Value::Null);
}

#[test]
fn missing_or_wrong_jsonrpc_is_rejected() {
    let r1 = reply(r#"{"id":3,"method":"ping"}"#).expect("expected error reply");
    assert_eq!(r1["error"]["code"], -32600);
    assert_eq!(r1["id"], 3);
    assert!(r1["error"]["message"]
        .as_str()
        .expect("error message string")
        .contains("jsonrpc"));

    let r2 = reply(r#"{"jsonrpc":"1.0","id":4,"method":"ping"}"#).expect("expected error reply");
    assert_eq!(r2["error"]["code"], -32600);
    assert_eq!(r2["id"], 4);

    let r3 = reply(r#"[{"id":5,"method":"ping"}]"#).expect("expected batch error reply");
    let arr = r3.as_array().expect("batch reply should be an array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["error"]["code"], -32600);
    assert_eq!(arr[0]["id"], 5);
}

#[test]
fn unreadable_id_is_rejected_with_null_id() {
    for raw in [
        r#"{"jsonrpc":"2.0","id":{"a":1},"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":true,"method":"ping"}"#,
    ] {
        let r = reply(raw).expect("expected error reply");
        assert_eq!(r["error"]["code"], -32600);
        assert_eq!(r["id"], Value::Null);
    }
}

#[test]
fn invalid_batch_entries_each_get_an_error() {
    let out =
        reply(r#"[1,{"jsonrpc":"2.0","id":2,"method":"ping"}]"#).expect("expected batch reply");
    let arr = out.as_array().expect("batch reply should be an array");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["error"]["code"], -32600);
    assert_eq!(arr[0]["id"], Value::Null);
    assert_eq!(arr[1]["id"], 2);
    assert!(arr[1].get("error").is_none());
}

fn initialize_version(params: &str) -> Value {
    let raw = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{params}}}"#);
    reply(&raw).expect("expected initialize reply")["result"]["protocolVersion"].clone()
}

#[test]
fn initialize_answers_each_supported_version_with_itself() {
    for &version in SUPPORTED_MCP_PROTOCOL_VERSIONS {
        let params = format!(r#"{{"protocolVersion":"{version}"}}"#);
        assert_eq!(initialize_version(&params), version);
    }
    assert_eq!(
        initialize_version(r#"{"protocolVersion":" 2025-03-26 "}"#),
        "2025-03-26"
    );
}

#[test]
fn initialize_unknown_or_missing_version_gets_newest() {
    for params in [
        r#"{"protocolVersion":"1999-01-01"}"#,
        r#"{"protocolVersion":""}"#,
        r#"{"protocolVersion":42}"#,
        r#"{}"#,
    ] {
        assert_eq!(initialize_version(params), "2025-11-25");
    }
}

#[test]
fn default_protocol_version_is_newest_supported() {
    assert_eq!(
        SUPPORTED_MCP_PROTOCOL_VERSIONS,
        ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"]
    );
    assert_eq!(
        DEFAULT_MCP_PROTOCOL_VERSION,
        SUPPORTED_MCP_PROTOCOL_VERSIONS[0]
    );
}

#[test]
fn list_projects_with_empty_registry_writes_nothing() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let storage =
        TrackerStorage::init(temp.path().join("proj"), "ProjOne", "01_core", "Core Phase")
            .expect("init storage");
    let cfg_dir = temp.path().join("cfg");

    let mut server = McpServer::from_storage(storage).with_registry_path(&cfg_dir);
    let out = server
        .call_tool("list_projects", serde_json::json!({}))
        .expect("list_projects");

    assert_eq!(out["total"], 0);
    assert_eq!(out["projects"], serde_json::json!([]));
    assert!(out["active_project_id"].is_null());
    assert!(!cfg_dir.exists());
}

#[test]
fn list_projects_leaves_an_existing_registry_byte_for_byte() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let storage =
        TrackerStorage::init(temp.path().join("proj"), "ProjOne", "01_core", "Core Phase")
            .expect("init storage");
    let cfg_dir = temp.path().join("cfg");

    register_project_in(
        &cfg_dir,
        storage.project_root(),
        Some("ProjOne"),
        vec![],
        true,
    )
    .expect("register project");
    let reg_file = cfg_dir.join("projects.toml");
    let before = fs::read(&reg_file).expect("read before");

    let mut server = McpServer::from_storage(storage).with_registry_path(&cfg_dir);
    let out = server
        .call_tool("list_projects", serde_json::json!({}))
        .expect("list_projects");

    assert_eq!(out["total"], 1);
    assert_eq!(out["active_project_id"], "projone");
    let after = fs::read(&reg_file).expect("read after");
    assert_eq!(after, before);
}

#[test]
fn switch_project_dry_run_leaves_registry() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let storage =
        TrackerStorage::init(temp.path().join("proj"), "ProjOne", "01_core", "Core Phase")
            .expect("init storage");
    let cfg_dir = temp.path().join("cfg");

    register_project_in(
        &cfg_dir,
        storage.project_root(),
        Some("ProjOne"),
        vec![],
        true,
    )
    .expect("register project");
    let reg_file = cfg_dir.join("projects.toml");
    let before = fs::read(&reg_file).expect("read before");

    let mut server = McpServer::from_storage(storage).with_registry_path(&cfg_dir);
    let out = server
        .call_tool("switch_project", serde_json::json!({ "id": "ProjOne" }))
        .expect("switch_project dry run");

    assert_eq!(out["dry_run"], true);
    assert_eq!(out["would_switch_to"]["name"], "ProjOne");
    let after = fs::read(&reg_file).expect("read after");
    assert_eq!(after, before);

    let err = server
        .call_tool("switch_project", serde_json::json!({ "id": "NoSuchProj" }))
        .expect_err("unknown project should error");
    assert!(matches!(
        err,
        TrackerError::NotFound {
            kind: "Project",
            ..
        }
    ));
}

#[test]
fn ingest_writing_mode_defaults_to_dry_run() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage =
        TrackerStorage::init(&proj_root, "ProjOne", "01_core", "Core Phase").expect("init storage");
    let demo_dir = proj_root.join("crates/demo");
    fs::create_dir_all(demo_dir.join("src")).expect("create crates/demo/src");
    fs::write(
        demo_dir.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .expect("write Cargo.toml");
    fs::write(demo_dir.join("src/lib.rs"), "pub fn demo() {}\n").expect("write lib.rs");

    let mut server = McpServer::from_storage(storage);
    let out = server
        .call_tool(
            "ingest_project_directory",
            serde_json::json!({ "write_manifests": true }),
        )
        .expect("ingest_project_directory dry run");

    assert_eq!(out["dry_run"], true);
    assert_eq!(out["would_write_manifests"], true);
    assert!(!demo_dir.join("nebulous.component.toml").exists());
}

#[test]
fn rollback_defaults_to_dry_run() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage =
        TrackerStorage::init(&proj_root, "ProjOne", "01_core", "Core Phase").expect("init storage");
    let scripts_dir = proj_root.join("scripts");
    fs::create_dir_all(&scripts_dir).expect("create scripts");
    fs::write(scripts_dir.join("deploy.sh"), "#!/bin/sh\necho ok\n").expect("write deploy.sh");

    let mut server = McpServer::from_storage(storage);
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy_scripts",
                "name": "Deploy Scripts",
                "relative_path": "scripts",
                "component_type": "build_scripts"
            }),
        )
        .expect("upsert component");
    server
        .call_tool(
            "pin_stable_release",
            serde_json::json!({
                "component_id": "deploy_scripts",
                "commit_sha": "abc1234",
                "dependency_pins": { "tool-a": "1.0.0" }
            }),
        )
        .expect("pin release");
    server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy_scripts",
                "dependency_name": "tool-a",
                "new_version": "2.0.0"
            }),
        )
        .expect("record rolling update");

    let manifest_path = scripts_dir.join("nebulous.component.toml");
    let before = fs::read(&manifest_path).expect("read component manifest before");

    let out = server
        .call_tool(
            "rollback_to_pinned_release",
            serde_json::json!({ "component_id": "deploy_scripts" }),
        )
        .expect("rollback dry run");

    assert_eq!(out["dry_run"], true);
    assert_eq!(out["component_id"], "deploy_scripts");
    assert_eq!(out["would_restore"], true);
    let after = fs::read(&manifest_path).expect("read component manifest after");
    assert_eq!(after, before);
}

#[test]
fn all_mcp_tools_reject_unknown_fields_and_accept_orrery() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage = TrackerStorage::init_standard(&proj_root, "ProjOne").expect("init storage");
    git2::Repository::init(&proj_root).expect("init git repo");
    let cfg_dir = temp.path().join("cfg");

    let mut server = McpServer::from_storage(storage).with_registry_path(&cfg_dir);
    let tools = McpServer::tools_list();
    assert_eq!(tools.len(), 27, "expected all 27 MCP tools");

    for tool in &tools {
        let err = server
            .call_tool(&tool.name, serde_json::json!({ "__unknown_param__": 1 }))
            .expect_err(&format!("tool '{}' must reject unknown fields", tool.name));
        assert!(
            matches!(err, TrackerError::ValidationError(_)),
            "tool '{}' expected ValidationError for unknown field, got: {err:?}",
            tool.name
        );
    }

    for tool_name in ["list_projects", "list_stages", "git_status"] {
        server
            .call_tool(tool_name, serde_json::json!({}))
            .unwrap_or_else(|e| panic!("{tool_name} must accept empty object: {e}"));
        server
            .call_tool(tool_name, Value::Null)
            .unwrap_or_else(|e| panic!("{tool_name} must accept null arguments: {e}"));
        server
            .call_tool(
                tool_name,
                serde_json::json!({ "orrery": { "event": "step_start" } }),
            )
            .unwrap_or_else(|e| panic!("{tool_name} must accept reserved orrery object: {e}"));
    }
}

#[test]
fn mcp_strict_enum_and_phase_alias_validation() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage = TrackerStorage::init_standard(&proj_root, "ProjOne").expect("init storage");

    let scripts_dir = proj_root.join("scripts");
    fs::create_dir_all(&scripts_dir).expect("create scripts");
    fs::write(scripts_dir.join("deploy.sh"), "#!/bin/sh\necho ok\n").expect("write deploy.sh");

    let (_, pre_item) = storage
        .create_item(
            CreateItemInput::new(ItemType::Task, "Pre-prod task").with_phase("pre_production"),
        )
        .expect("create pre_production item");
    let (_, prod_item) = storage
        .create_item(CreateItemInput::new(ItemType::Task, "Prod task").with_phase("production"))
        .expect("create production item");

    let mut server = McpServer::from_storage(storage);

    // 1. upsert_component_manifest rejects unrecognized component_type without writing a manifest.
    let err = server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "bad_comp",
                "name": "Bad Component",
                "relative_path": "scripts",
                "component_type": "not_a_type"
            }),
        )
        .expect_err("invalid component_type must fail");
    assert!(
        matches!(err, TrackerError::ValidationError(_)),
        "expected ValidationError for invalid component_type, got: {err:?}"
    );
    let manifest_path = scripts_dir.join("nebulous.component.toml");
    assert!(
        !manifest_path.exists(),
        "invalid component_type must not write manifest"
    );

    // Create a valid component for rolling update validation tests.
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy_scripts",
                "name": "Deploy Scripts",
                "relative_path": "scripts",
                "component_type": "build_scripts"
            }),
        )
        .expect("valid component upsert should succeed");
    let manifest_before = fs::read(&manifest_path).expect("read component manifest before");
    let items_before = server
        .call_tool("list_items", serde_json::json!({}))
        .expect("list_items before")["total"]
        .as_u64()
        .expect("total u64");

    // 2. record_rolling_update rejects invalid item_type and severity before mutating disk.
    for (field, bad_val) in [("item_type", "not_a_kind"), ("severity", "not_a_sev")] {
        let mut args = serde_json::json!({
            "component_id": "deploy_scripts",
            "dependency_name": "tool-a",
            "new_version": "2.0.0"
        });
        args[field] = serde_json::json!(bad_val);
        let err = server
            .call_tool("record_rolling_update", args)
            .expect_err(&format!("invalid {field} must fail"));
        assert!(
            matches!(err, TrackerError::ValidationError(_)),
            "expected ValidationError for invalid {field}, got: {err:?}"
        );
        let manifest_after = fs::read(&manifest_path).expect("read component manifest after");
        assert_eq!(
            manifest_after, manifest_before,
            "invalid {field} must not mutate component manifest"
        );
        let items_after = server
            .call_tool("list_items", serde_json::json!({}))
            .expect("list_items after")["total"]
            .as_u64()
            .expect("total u64");
        assert_eq!(
            items_after, items_before,
            "invalid {field} must not create a tracking item"
        );
    }

    // 3. list_items, list_crate_boundaries, and get_active_task resolve phase aliases.
    let pre_list = server
        .call_tool("list_items", serde_json::json!({ "phase": "pre" }))
        .expect("list_items with 'pre' alias");
    assert_eq!(pre_list["total"], 1);
    assert_eq!(pre_list["items"][0]["id"], pre_item.manifest.item.id);

    let prod_list = server
        .call_tool("list_items", serde_json::json!({ "phase": "prod" }))
        .expect("list_items with 'prod' alias");
    assert_eq!(prod_list["total"], 1);
    assert_eq!(prod_list["items"][0]["id"], prod_item.manifest.item.id);

    let pre_bounds = server
        .call_tool(
            "list_crate_boundaries",
            serde_json::json!({ "phase": "pre" }),
        )
        .expect("list_crate_boundaries with 'pre' alias");
    assert_eq!(pre_bounds["phase_id"], "pre_production");

    let prod_bounds = server
        .call_tool(
            "list_crate_boundaries",
            serde_json::json!({ "phase": "prod" }),
        )
        .expect("list_crate_boundaries with 'prod' alias");
    assert_eq!(prod_bounds["phase_id"], "production");

    let pre_active = server
        .call_tool("get_active_task", serde_json::json!({ "phase": "pre" }))
        .expect("get_active_task with 'pre' alias");
    assert_eq!(pre_active["active"], true);
    assert_eq!(pre_active["id"], pre_item.manifest.item.id);
    assert_eq!(pre_active["phase_id"], "pre_production");

    let prod_active = server
        .call_tool("get_active_task", serde_json::json!({ "phase": "prod" }))
        .expect("get_active_task with 'prod' alias");
    assert_eq!(prod_active["active"], true);
    assert_eq!(prod_active["id"], prod_item.manifest.item.id);
    assert_eq!(prod_active["phase_id"], "production");
}

#[test]
fn mcp_component_mutations_serialize_under_write_lock() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::thread;
    use std::time::Duration;

    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage =
        TrackerStorage::init_standard(&root, "LockSerializeTest").expect("init standard tracker");

    fs::create_dir_all(root.join("deploy")).expect("create deploy dir");
    let mut setup_server = McpServer::new(Some(storage.clone()));
    setup_server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("initial component upsert should succeed");

    let lock_released = Arc::new(AtomicBool::new(false));
    let (locked_tx, locked_rx) = mpsc::channel();

    let holder_storage = storage.clone();
    let holder_released = Arc::clone(&lock_released);
    let holder = thread::spawn(move || {
        holder_storage
            .with_write_lock(|_| {
                locked_tx.send(()).expect("signal lock acquired");
                thread::sleep(Duration::from_millis(180));
                holder_released.store(true, Ordering::SeqCst);
                Ok(())
            })
            .expect("holder with_write_lock should succeed");
    });

    locked_rx.recv().expect("wait for holder to acquire lock");

    let upsert_storage = storage.clone();
    let upsert_released = Arc::clone(&lock_released);
    let upsert_worker = thread::spawn(move || {
        let mut server = McpServer::new(Some(upsert_storage));
        let out = server
            .call_tool(
                "upsert_component_manifest",
                serde_json::json!({
                    "id": "deploy",
                    "tags": ["serialized", "locked"]
                }),
            )
            .expect("upsert_component_manifest should succeed after lock release");
        assert!(
            upsert_released.load(Ordering::SeqCst),
            "upsert_component_manifest must wait for .tracker/.lock release"
        );
        out
    });

    let rolling_storage = storage.clone();
    let rolling_released = Arc::clone(&lock_released);
    let rolling_worker = thread::spawn(move || {
        let mut server = McpServer::new(Some(rolling_storage));
        let out = server
            .call_tool(
                "record_rolling_update",
                serde_json::json!({
                    "component_id": "deploy",
                    "dependency_name": "tool-lock",
                    "new_version": "3.1.0",
                    "create_tracking_item": true
                }),
            )
            .expect("record_rolling_update should succeed after lock release");
        assert!(
            rolling_released.load(Ordering::SeqCst),
            "record_rolling_update must wait for .tracker/.lock release"
        );
        out
    });

    holder.join().expect("holder thread should not panic");
    let _upsert_out = upsert_worker
        .join()
        .expect("upsert worker should not panic");
    let rolling_out = rolling_worker
        .join()
        .expect("rolling worker should not panic");

    let final_manifest = storage
        .read_component_manifest("deploy")
        .expect("read final component manifest");
    assert_eq!(
        final_manifest.tags,
        vec!["serialized".to_string(), "locked".to_string()],
        "tags written by upsert_component_manifest must be preserved"
    );
    assert!(
        final_manifest
            .dependencies
            .iter()
            .any(|d| d.name == "tool-lock"),
        "dependency added by record_rolling_update must be preserved"
    );
    assert_eq!(
        final_manifest.rolling_updates.len(),
        1,
        "rolling update entry must be preserved"
    );
    assert_eq!(
        final_manifest.rolling_updates[0].dependency_name,
        "tool-lock"
    );
    assert_eq!(final_manifest.rolling_updates[0].new_version, "3.1.0");
    assert!(
        rolling_out["tracked_item_id"].as_str().is_some(),
        "record_rolling_update should have created a tracking item"
    );
}

#[test]
fn mcp_create_item_and_upsert_component_return_relative_paths() {
    use std::path::Path;

    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage =
        TrackerStorage::init(&proj_root, "RelPaths", "01_core", "Core Phase").expect("init");
    let demo_dir = proj_root.join("crates/demo");
    fs::create_dir_all(&demo_dir).expect("create crates/demo");
    let root = storage.project_root();
    let temp_str = temp.path().to_string_lossy().to_string();

    let mut server = McpServer::from_storage(storage);

    let created = server
        .call_tool(
            "create_item",
            serde_json::json!({
                "type": "bug",
                "title": "Verify relative item paths",
                "phase": "01_core"
            }),
        )
        .expect("create_item should succeed");
    let item_toml = created["item_toml"]
        .as_str()
        .expect("item_toml must be a string");
    let desc_md = created["desc_md"]
        .as_str()
        .expect("desc_md must be a string");

    let upserted_sub = server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "demo",
                "name": "Demo Crate",
                "relative_path": "crates/demo",
                "component_type": "rust_crate"
            }),
        )
        .expect("upsert_component_manifest (subdir) should succeed");
    let manifest_path = upserted_sub["manifest_path"]
        .as_str()
        .expect("manifest_path must be a string");

    let upserted_root = server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "root_comp",
                "name": "Root Component",
                "relative_path": ".",
                "component_type": "cli_crate"
            }),
        )
        .expect("upsert_component_manifest (root) should succeed");
    let root_manifest_path = upserted_root["manifest_path"]
        .as_str()
        .expect("root manifest_path must be a string");

    for (label, p) in [
        ("item_toml", item_toml),
        ("desc_md", desc_md),
        ("manifest_path", manifest_path),
        ("root_manifest_path", root_manifest_path),
    ] {
        assert!(
            Path::new(p).is_relative(),
            "{label} must be relative, got '{p}'"
        );
        assert!(
            !p.starts_with('/'),
            "{label} must not start with '/', got '{p}'"
        );
        assert!(
            !p.contains(&temp_str),
            "{label} must not leak temp dir '{temp_str}', got '{p}'"
        );
        assert!(
            root.join(p).is_file(),
            "{label} joined with project_root must resolve to written file: {}",
            root.join(p).display()
        );
    }

    assert!(item_toml.starts_with(".tracker/phases/"));
    assert!(desc_md.starts_with(".tracker/phases/"));
    assert_eq!(manifest_path, "crates/demo/nebulous.component.toml");
    assert_eq!(root_manifest_path, "nebulous.component.toml");
}

#[test]
fn mcp_switch_project_is_session_only_by_default_and_persists_when_requested() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let storage_one = TrackerStorage::init(
        temp.path().join("proj1"),
        "ProjOne",
        "01_core",
        "Core Phase",
    )
    .expect("init proj1");
    let storage_two = TrackerStorage::init(
        temp.path().join("proj2"),
        "ProjTwo",
        "01_core",
        "Core Phase",
    )
    .expect("init proj2");

    storage_one
        .create_item(CreateItemInput::new(ItemType::Task, "Only in ProjOne"))
        .expect("create item in proj1");
    storage_two
        .create_item(CreateItemInput::new(ItemType::Bug, "Only in ProjTwo"))
        .expect("create item in proj2");

    let cfg_dir = temp.path().join("cfg");
    register_project_in(
        &cfg_dir,
        storage_one.project_root(),
        Some("ProjOne"),
        vec![],
        true,
    )
    .expect("register ProjOne");
    register_project_in(
        &cfg_dir,
        storage_two.project_root(),
        Some("ProjTwo"),
        vec![],
        false,
    )
    .expect("register ProjTwo");

    let reg_file = cfg_dir.join("projects.toml");
    let before = fs::read_to_string(&reg_file).expect("read projects.toml before");
    assert!(
        before.contains("active_project_id = \"projone\""),
        "expected projone active initially, got:\n{before}"
    );

    let mut server = McpServer::from_storage(storage_one).with_registry_path(&cfg_dir);

    // Dry run reports persist flag without modifying session or registry.
    let dry = server
        .call_tool(
            "switch_project",
            serde_json::json!({ "id_or_name": "ProjTwo" }),
        )
        .expect("dry_run switch_project");
    assert_eq!(dry["dry_run"], true);
    assert_eq!(dry["persist"], false);
    assert_eq!(dry["would_switch_to"]["id"], "projtwo");

    // Default (persist omitted => false) switches only the session, leaving projects.toml untouched.
    let session_sw = server
        .call_tool(
            "switch_project",
            serde_json::json!({ "id_or_name": "ProjTwo", "dry_run": false }),
        )
        .expect("session switch_project");
    assert_eq!(session_sw["active_project_id"], "projtwo");
    assert_eq!(session_sw["persisted"], false);

    let items = server
        .call_tool("list_items", serde_json::json!({}))
        .expect("list_items after session switch");
    assert_eq!(items["total"], 1);
    assert_eq!(items["items"][0]["title"], "Only in ProjTwo");

    let after_session = fs::read_to_string(&reg_file).expect("read projects.toml after session");
    assert_eq!(after_session, before);
    assert!(after_session.contains("active_project_id = \"projone\""));

    // Explicit persist: true updates projects.toml on disk.
    let persisted_sw = server
        .call_tool(
            "switch_project",
            serde_json::json!({ "id_or_name": "ProjTwo", "dry_run": false, "persist": true }),
        )
        .expect("persisted switch_project");
    assert_eq!(persisted_sw["active_project_id"], "projtwo");
    assert_eq!(persisted_sw["persisted"], true);

    let after_persist = fs::read_to_string(&reg_file).expect("read projects.toml after persist");
    assert!(
        after_persist.contains("active_project_id = \"projtwo\""),
        "expected projtwo persisted on disk, got:\n{after_persist}"
    );
}

#[test]
fn record_rolling_update_does_not_mutate_manifest_when_create_item_fails() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "RollingAtomicityTest")
        .expect("init standard tracker");

    let comp_dir = root.join("deploy");
    fs::create_dir_all(&comp_dir).expect("create deploy dir");
    let mut server = McpServer::new(Some(storage.clone()));
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("component upsert should succeed");

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let project_toml_path = root.join(".tracker/project.toml");
    let manifest_before = fs::read(&manifest_path).expect("read component manifest before");
    let project_before = fs::read(&project_toml_path).expect("read project.toml before");

    let err = server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy",
                "dependency_name": "new-upstream-dep",
                "new_version": "1.2.3",
                "create_tracking_item": true,
                "phase_id": "nonexistent_phase"
            }),
        )
        .expect_err("record_rolling_update must fail when phase_id does not exist");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error message"
    );

    let manifest_after_parsed = storage
        .read_component_manifest("deploy")
        .expect("read component manifest after failed call");
    assert!(
        manifest_after_parsed.dependencies.is_empty(),
        "dependencies must remain empty after failed create_item, got: {:?}",
        manifest_after_parsed.dependencies
    );
    assert!(
        manifest_after_parsed.rolling_updates.is_empty(),
        "rolling_updates must remain empty after failed create_item, got: {:?}",
        manifest_after_parsed.rolling_updates
    );

    let manifest_after = fs::read(&manifest_path).expect("read component manifest bytes after");
    assert_eq!(
        manifest_after, manifest_before,
        "nebulous.component.toml must remain unmodified after failed create_item"
    );
    let project_after = fs::read(&project_toml_path).expect("read project.toml bytes after");
    assert_eq!(
        project_after, project_before,
        ".tracker/project.toml must remain unmodified after failed create_item"
    );
}

#[test]
fn record_rolling_update_rolls_back_created_item_when_manifest_write_fails() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "RollingRollbackCreateTest")
        .expect("init standard tracker");

    let comp_dir = root.join("deploy");
    fs::create_dir_all(&comp_dir).expect("create deploy dir");
    let mut server = McpServer::new(Some(storage.clone()));
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("component upsert should succeed");

    // Replace nebulous.component.toml with a directory so read_component_manifest falls back to
    // project.toml while write_component_manifest fails deterministically cross-platform.
    let manifest_path = comp_dir.join("nebulous.component.toml");
    fs::remove_file(&manifest_path).expect("remove manifest file");
    fs::create_dir(&manifest_path).expect("create directory blocking manifest path");

    let err = server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy",
                "dependency_name": "upstream-pkg",
                "new_version": "2.0.0",
                "create_tracking_item": true
            }),
        )
        .expect_err("record_rolling_update must fail when manifest write fails");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error message"
    );

    let index = storage
        .load_index()
        .expect("load index after failed record_rolling_update");
    assert!(
        index.all_items().is_empty(),
        "expected zero items in index after rollback, got: {:?}",
        index
            .all_items()
            .into_iter()
            .map(|loc| loc.stub.id)
            .collect::<Vec<_>>()
    );

    let project = storage
        .read_project()
        .expect("read project.toml after rollback");
    assert_eq!(project.counters.bug, 0, "bug counter must remain 0");
    assert_eq!(project.counters.feature, 0, "feature counter must remain 0");
    assert_eq!(project.counters.task, 0, "task counter must remain 0");

    for phase in &index.phases {
        for scope in &phase.scopes {
            let items_dir = root
                .join(".tracker/phases")
                .join(&phase.phase_id)
                .join("domains")
                .join(&scope.scope_id)
                .join("items");
            if items_dir.is_dir() {
                let entries: Vec<_> = fs::read_dir(&items_dir)
                    .expect("read items dir")
                    .flatten()
                    .collect();
                assert!(
                    entries.is_empty(),
                    "expected no item directories remaining in {}, found: {:?}",
                    items_dir.display(),
                    entries
                );
            }
        }
    }

    let deploy = project
        .components
        .find("deploy")
        .expect("deploy component must remain registered in project.toml");
    assert!(
        deploy.dependencies.is_empty(),
        "deploy dependencies must remain empty, got: {:?}",
        deploy.dependencies
    );
    assert!(
        deploy.rolling_updates.is_empty(),
        "deploy rolling_updates must remain empty, got: {:?}",
        deploy.rolling_updates
    );
}

#[test]
fn record_rolling_update_rolls_back_desc_edit_when_manifest_write_fails() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "RollingRollbackDescTest")
        .expect("init standard tracker");

    let comp_dir = root.join("deploy");
    fs::create_dir_all(&comp_dir).expect("create deploy dir");
    let mut server = McpServer::new(Some(storage.clone()));
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("component upsert should succeed");

    let (loc, _) = storage
        .create_item(CreateItemInput::new(ItemType::Bug, "Existing deploy bug"))
        .expect("create BUG-0001");
    assert_eq!(loc.stub.id, "BUG-0001");

    let desc_path = storage
        .item_desc_path(&loc.phase_id, &loc.scope_id, &loc.stub.id)
        .expect("resolve BUG-0001 desc.md path");
    let desc_before = fs::read(&desc_path).expect("read BUG-0001 desc.md before");

    // Replace nebulous.component.toml with a directory so read_component_manifest falls back to
    // project.toml while write_component_manifest fails deterministically cross-platform.
    let manifest_path = comp_dir.join("nebulous.component.toml");
    fs::remove_file(&manifest_path).expect("remove manifest file");
    fs::create_dir(&manifest_path).expect("create directory blocking manifest path");

    let err = server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy",
                "dependency_name": "upstream-pkg",
                "new_version": "2.0.0",
                "tracked_item_id": "BUG-0001"
            }),
        )
        .expect_err("record_rolling_update must fail when manifest write fails");
    assert!(
        !err.to_string().is_empty(),
        "expected non-empty error message"
    );

    let desc_after = fs::read(&desc_path).expect("read BUG-0001 desc.md after");
    assert_eq!(
        desc_after, desc_before,
        "BUG-0001 desc.md must be byte-for-byte identical after manifest-write rollback"
    );

    let project = storage
        .read_project()
        .expect("read project.toml after rollback");
    let deploy = project
        .components
        .find("deploy")
        .expect("deploy component must remain registered in project.toml");
    assert!(
        deploy.dependencies.is_empty(),
        "deploy dependencies must remain empty, got: {:?}",
        deploy.dependencies
    );
    assert!(
        deploy.rolling_updates.is_empty(),
        "deploy rolling_updates must remain empty, got: {:?}",
        deploy.rolling_updates
    );
}

#[test]
fn record_rolling_update_restores_component_manifest_and_desc_when_project_write_fails() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "RollingRollbackProjectWriteTest")
        .expect("init standard tracker");

    let comp_dir = root.join("deploy");
    fs::create_dir_all(&comp_dir).expect("create deploy dir");
    let mut server = McpServer::new(Some(storage.clone()));
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("component upsert should succeed");

    let (loc, _) = storage
        .create_item(CreateItemInput::new(ItemType::Bug, "Existing deploy bug"))
        .expect("create BUG-0001");
    assert_eq!(loc.stub.id, "BUG-0001");

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let manifest_before =
        fs::read(&manifest_path).expect("snapshot deploy/nebulous.component.toml");
    let desc_path = storage
        .item_desc_path(&loc.phase_id, &loc.scope_id, &loc.stub.id)
        .expect("resolve BUG-0001 desc.md path");
    let desc_before = fs::read(&desc_path).expect("snapshot BUG-0001 desc.md");
    let project_toml_path = root.join(".tracker/project.toml");

    let err = storage
        .with_write_lock(|locked| {
            let _ = locked
                .read_project()
                .expect("warm read_project cache under write lock");
            fs::remove_file(&project_toml_path).expect("remove project.toml");
            fs::create_dir(&project_toml_path).expect("replace project.toml with directory");
            fs::write(project_toml_path.join("blocker"), b"non-empty")
                .expect("make project.toml directory non-empty");
            Ok(server.call_tool(
                "record_rolling_update",
                serde_json::json!({
                    "component_id": "deploy",
                    "dependency_name": "upstream-pkg",
                    "new_version": "2.0.0",
                    "tracked_item_id": "BUG-0001"
                }),
            ))
        })
        .expect("outer lock should succeed")
        .expect_err("record_rolling_update must fail when project.toml write fails");

    assert!(
        !matches!(err, TrackerError::ValidationError(_)),
        "expected non-ValidationError persistence failure, got: {err:?}"
    );

    let manifest_after =
        fs::read(&manifest_path).expect("read deploy/nebulous.component.toml after");
    assert_eq!(
        manifest_after, manifest_before,
        "deploy/nebulous.component.toml must be byte-for-byte identical after project-write rollback"
    );
    let desc_after = fs::read(&desc_path).expect("read BUG-0001 desc.md after");
    assert_eq!(
        desc_after, desc_before,
        "BUG-0001 desc.md must be byte-for-byte identical after project-write rollback"
    );
}

#[test]
fn record_rolling_update_combined_rollback_failure_is_not_validation_error() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "RollingCombinedRollbackFailureTest")
        .expect("init standard tracker");

    let comp_dir = root.join("deploy");
    fs::create_dir_all(&comp_dir).expect("create deploy dir");
    let mut server = McpServer::new(Some(storage.clone()));
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "deploy",
                "name": "Deploy Scripts",
                "relative_path": "deploy",
                "component_type": "build_scripts"
            }),
        )
        .expect("component upsert should succeed");

    // Replace deploy/nebulous.component.toml with a directory so write_component_manifest fails.
    let manifest_path = comp_dir.join("nebulous.component.toml");
    fs::remove_file(&manifest_path).expect("remove manifest file");
    fs::create_dir(&manifest_path).expect("create directory blocking manifest path");

    // Create an unregistered phase with an invalid ID so load_index and create_item succeed
    // while reconcile_indexes() fails during CreatedItem rollback.
    let bad_phase_dir = root.join(".tracker/phases/bad_phase");
    fs::create_dir_all(&bad_phase_dir).expect("create bad_phase dir");
    fs::write(
        bad_phase_dir.join("phase.toml"),
        "[phase]\nid = \"../invalid\"\ntitle = \"Bad Phase\"\n",
    )
    .expect("write bad phase.toml");

    let err = server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "deploy",
                "dependency_name": "upstream-pkg",
                "new_version": "2.0.0",
                "create_tracking_item": true
            }),
        )
        .expect_err("record_rolling_update must fail when manifest write and rollback fail");

    assert!(
        matches!(err, TrackerError::RawIo(_)),
        "expected TrackerError::RawIo on combined rollback failure, got: {err:?}"
    );
    let msg = err.to_string();
    assert!(
        msg.contains("rollback also failed"),
        "expected error message to mention 'rollback also failed', got: {msg}"
    );
    assert!(
        msg.contains("reconcile indexes"),
        "expected error message to mention 'reconcile indexes', got: {msg}"
    );
}

#[test]
fn mcp_rollback_explicit_missing_item_returns_error_without_mutating_manifest() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "McpRollbackExplicitItemTest")
        .expect("init standard tracker");

    let comp_dir = root.join("pkg");
    fs::create_dir_all(&comp_dir).expect("create pkg dir");
    let mut server = McpServer::from_storage(storage);
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "pkg",
                "name": "Package Component",
                "relative_path": "pkg",
                "component_type": "custom"
            }),
        )
        .expect("upsert component");
    server
        .call_tool(
            "pin_stable_release",
            serde_json::json!({
                "component_id": "pkg",
                "commit_sha": "good1234",
                "dependency_pins": { "tool-a": "1.0.0" }
            }),
        )
        .expect("pin stable release");
    server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "pkg",
                "dependency_name": "tool-a",
                "new_version": "2.0.0"
            }),
        )
        .expect("record rolling update");

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let before = fs::read(&manifest_path).expect("read component manifest before");

    let raw_reply = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"rollback_to_pinned_release","arguments":{"component_id":"pkg","dry_run":false,"restore_manifest":true,"item_id":"BUG-9999"}}}"#,
        )
        .expect("tools/call must return a JSON-RPC reply");
    let reply: Value = serde_json::from_str(&raw_reply).expect("parse JSON-RPC reply");

    assert_eq!(
        reply["result"]["isError"], true,
        "expected isError: true for missing explicit item_id, got: {reply}"
    );
    let reply_text = reply["result"].to_string();
    assert!(
        reply_text.contains("BUG-9999"),
        "expected error response to reference BUG-9999, got: {reply_text}"
    );

    let after = fs::read(&manifest_path).expect("read component manifest after");
    assert_eq!(
        after, before,
        "nebulous.component.toml must remain unmodified when explicit item_id is missing"
    );
}

#[test]
fn rollback_to_pinned_release_dry_run_rejects_nonexistent_explicit_item_id() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let storage = TrackerStorage::init_standard(&root, "McpRollbackDryRunExplicitItemTest")
        .expect("init standard tracker");

    let comp_dir = root.join("pkg");
    fs::create_dir_all(&comp_dir).expect("create pkg dir");
    let mut server = McpServer::from_storage(storage);
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "pkg",
                "name": "Package Component",
                "relative_path": "pkg",
                "component_type": "custom"
            }),
        )
        .expect("upsert component");
    server
        .call_tool(
            "pin_stable_release",
            serde_json::json!({
                "component_id": "pkg",
                "commit_sha": "good1234",
                "dependency_pins": { "tool-a": "1.0.0" }
            }),
        )
        .expect("pin stable release");
    server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "pkg",
                "dependency_name": "tool-a",
                "new_version": "2.0.0"
            }),
        )
        .expect("record rolling update");

    let created = server
        .call_tool(
            "create_item",
            serde_json::json!({
                "type": "bug",
                "title": "Existing item for rollback preview"
            }),
        )
        .expect("create_item should succeed");
    let valid_id = created["id"]
        .as_str()
        .expect("created item id must be a string")
        .to_string();

    let manifest_path = comp_dir.join("nebulous.component.toml");
    let before = fs::read(&manifest_path).expect("read component manifest before");

    let default_dry_run_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":43,"method":"tools/call","params":{"name":"rollback_to_pinned_release","arguments":{"component_id":"pkg","item_id":"BUG-9999"}}}"#,
        )
        .expect("tools/call must return a JSON-RPC reply");
    let default_dry_run_reply: Value =
        serde_json::from_str(&default_dry_run_raw).expect("parse JSON-RPC reply");
    assert_eq!(
        default_dry_run_reply["result"]["isError"], true,
        "expected isError: true for omitted dry_run with missing explicit item_id, got: {default_dry_run_reply}"
    );
    assert!(
        default_dry_run_reply["result"]
            .to_string()
            .contains("BUG-9999"),
        "expected error response to reference BUG-9999, got: {default_dry_run_reply}"
    );
    assert_eq!(
        fs::read(&manifest_path).expect("read component manifest after default dry_run"),
        before,
        "nebulous.component.toml must remain unmodified after default dry_run error"
    );

    let explicit_dry_run_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":44,"method":"tools/call","params":{"name":"rollback_to_pinned_release","arguments":{"component_id":"pkg","dry_run":true,"item_id":"BUG-9999"}}}"#,
        )
        .expect("tools/call must return a JSON-RPC reply");
    let explicit_dry_run_reply: Value =
        serde_json::from_str(&explicit_dry_run_raw).expect("parse JSON-RPC reply");
    assert_eq!(
        explicit_dry_run_reply["result"]["isError"], true,
        "expected isError: true for dry_run: true with missing explicit item_id, got: {explicit_dry_run_reply}"
    );
    assert!(
        explicit_dry_run_reply["result"]
            .to_string()
            .contains("BUG-9999"),
        "expected error response to reference BUG-9999, got: {explicit_dry_run_reply}"
    );
    assert_eq!(
        fs::read(&manifest_path).expect("read component manifest after explicit dry_run"),
        before,
        "nebulous.component.toml must remain unmodified after explicit dry_run error"
    );

    let valid_request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 45,
        "method": "tools/call",
        "params": {
            "name": "rollback_to_pinned_release",
            "arguments": {
                "component_id": "pkg",
                "dry_run": true,
                "item_id": valid_id
            }
        }
    })
    .to_string();
    let valid_raw = server
        .handle_raw_message(&valid_request)
        .expect("tools/call must return a JSON-RPC reply");
    let valid_reply: Value = serde_json::from_str(&valid_raw).expect("parse JSON-RPC reply");
    assert_ne!(
        valid_reply["result"]["isError"], true,
        "expected non-error reply for dry_run: true with valid explicit item_id, got: {valid_reply}"
    );
    assert_eq!(
        valid_reply["result"]["structuredContent"]["dry_run"], true,
        "expected structuredContent.dry_run == true, got: {valid_reply}"
    );
    assert_eq!(
        valid_reply["result"]["structuredContent"]["would_record_regression_on"], valid_id,
        "expected would_record_regression_on == {valid_id}, got: {valid_reply}"
    );
    assert_eq!(
        fs::read(&manifest_path).expect("read component manifest after valid dry_run"),
        before,
        "nebulous.component.toml must remain unmodified after valid dry_run preview"
    );
}

#[test]
fn record_rolling_update_defaults_kind_to_cargo_and_schemas_are_neutral() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage = TrackerStorage::init_standard(&proj_root, "ProjNeutral").expect("init storage");

    let pkg_dir = proj_root.join("packaging");
    fs::create_dir_all(&pkg_dir).expect("create packaging dir");
    fs::write(pkg_dir.join("build.sh"), "#!/bin/sh\necho ok\n").expect("write build.sh");

    let mut server = McpServer::from_storage(storage);
    server
        .call_tool(
            "upsert_component_manifest",
            serde_json::json!({
                "id": "app_bundle",
                "name": "App Bundle",
                "relative_path": "packaging",
                "component_type": "build_scripts"
            }),
        )
        .expect("upsert component manifest");

    let tools_list_raw = server
        .handle_raw_message(r#"{"jsonrpc":"2.0","id":50,"method":"tools/list"}"#)
        .expect("tools/list must return a JSON-RPC reply");
    let tools_list_reply: Value =
        serde_json::from_str(&tools_list_raw).expect("parse tools/list reply");
    let tools = tools_list_reply["result"]["tools"]
        .as_array()
        .expect("tools/list result.tools array");

    for expected in [
        "record_rolling_update",
        "record_verification_run",
        "pin_stable_release",
        "rollback_to_pinned_release",
    ] {
        assert!(
            tools.iter().any(|t| t["name"] == expected),
            "expected Suite-3 tool '{expected}' in tools/list"
        );
    }

    let upsert_tool = tools
        .iter()
        .find(|t| t["name"] == "upsert_component_manifest")
        .expect("upsert_component_manifest in tools/list");
    assert!(
        upsert_tool["inputSchema"]
            .to_string()
            .contains("app_bundle"),
        "expected neutral 'app_bundle' example in upsert_component_manifest schema"
    );

    let rolling_tool = tools
        .iter()
        .find(|t| t["name"] == "record_rolling_update")
        .expect("record_rolling_update in tools/list");
    assert!(
        rolling_tool["inputSchema"]
            .to_string()
            .contains("scripts/build.sh"),
        "expected neutral 'scripts/build.sh' example in record_rolling_update schema"
    );

    server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "app_bundle",
                "dependency_name": "serde",
                "new_version": "1.0.200"
            }),
        )
        .expect("record_rolling_update without kind");

    server
        .call_tool(
            "record_rolling_update",
            serde_json::json!({
                "component_id": "app_bundle",
                "dependency_name": "vite",
                "kind": "npm",
                "new_version": "5.4.0"
            }),
        )
        .expect("record_rolling_update with explicit kind");

    let manifest_raw =
        fs::read_to_string(pkg_dir.join("nebulous.component.toml")).expect("read manifest");
    let manifest: toml::Value = toml::from_str(&manifest_raw).expect("parse manifest TOML");
    let updates = manifest["rolling_updates"]
        .as_array()
        .expect("rolling_updates array in manifest");
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[0]["kind"].as_str(), Some("cargo"));
    assert_eq!(updates[1]["kind"].as_str(), Some("npm"));
}

#[test]
fn git_commit_documented_dry_run_rejects_nonexistent_explicit_item_id() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let repo = git2::Repository::init(&root).expect("init git repo");
    let storage = TrackerStorage::init_standard(&root, "McpGitCommitDryRunExplicitItemTest")
        .expect("init standard tracker");

    let mut index = repo.index().expect("open git index");
    index
        .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
        .expect("stage initial tracker files");
    let tree_id = index.write_tree().expect("write initial tree");
    let tree = repo.find_tree(tree_id).expect("find initial tree");
    let sig = git2::Signature::now("testuser", "testuser@example.com")
        .expect("create placeholder git signature");
    let initial_head = repo
        .commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
        .expect("create initial commit");

    let mut server = McpServer::from_storage(storage);
    let created = server
        .call_tool(
            "create_item",
            serde_json::json!({
                "type": "bug",
                "title": "Existing item for git_commit_documented dry_run preview"
            }),
        )
        .expect("create_item should succeed");
    let valid_id = created["id"]
        .as_str()
        .expect("created item id must be a string")
        .to_string();

    let default_dry_run_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":60,"method":"tools/call","params":{"name":"git_commit_documented","arguments":{"summary":"Preview commit","item_id":"BUG-9999"}}}"#,
        )
        .expect("tools/call must return a JSON-RPC reply");
    let default_dry_run_reply: Value =
        serde_json::from_str(&default_dry_run_raw).expect("parse JSON-RPC reply");
    assert_eq!(
        default_dry_run_reply["result"]["isError"], true,
        "expected isError: true for omitted dry_run with missing explicit item_id, got: {default_dry_run_reply}"
    );
    assert!(
        default_dry_run_reply["result"]
            .to_string()
            .contains("BUG-9999"),
        "expected error response to reference BUG-9999, got: {default_dry_run_reply}"
    );
    assert_eq!(
        repo.head().expect("read HEAD").target(),
        Some(initial_head),
        "HEAD must remain unchanged after omitted dry_run error"
    );

    let explicit_dry_run_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":61,"method":"tools/call","params":{"name":"git_commit_documented","arguments":{"summary":"Preview commit","dry_run":true,"item_id":"BUG-9999"}}}"#,
        )
        .expect("tools/call must return a JSON-RPC reply");
    let explicit_dry_run_reply: Value =
        serde_json::from_str(&explicit_dry_run_raw).expect("parse JSON-RPC reply");
    assert_eq!(
        explicit_dry_run_reply["result"]["isError"], true,
        "expected isError: true for dry_run: true with missing explicit item_id, got: {explicit_dry_run_reply}"
    );
    assert!(
        explicit_dry_run_reply["result"]
            .to_string()
            .contains("BUG-9999"),
        "expected error response to reference BUG-9999, got: {explicit_dry_run_reply}"
    );
    assert_eq!(
        repo.head().expect("read HEAD").target(),
        Some(initial_head),
        "HEAD must remain unchanged after explicit dry_run error"
    );

    let valid_request = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 62,
        "method": "tools/call",
        "params": {
            "name": "git_commit_documented",
            "arguments": {
                "summary": "Preview commit",
                "dry_run": true,
                "item_id": valid_id
            }
        }
    })
    .to_string();
    let valid_raw = server
        .handle_raw_message(&valid_request)
        .expect("tools/call must return a JSON-RPC reply");
    let valid_reply: Value = serde_json::from_str(&valid_raw).expect("parse JSON-RPC reply");
    assert_eq!(
        valid_reply["result"]["isError"], false,
        "expected isError: false for dry_run: true with valid explicit item_id, got: {valid_reply}"
    );
    assert_eq!(
        valid_reply["result"]["structuredContent"]["dry_run"], true,
        "expected structuredContent.dry_run == true, got: {valid_reply}"
    );
    assert_eq!(
        repo.head().expect("read HEAD").target(),
        Some(initial_head),
        "HEAD must remain unchanged after valid dry_run preview"
    );
}

#[test]
fn mcp_discover_explicit_root_does_not_fall_back_to_registry_or_cwd() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let cfg_dir = temp.path().join("cfg");
    let active_proj = temp.path().join("active_proj");
    let empty_root = temp.path().join("empty_root");
    let empty_root_2 = temp.path().join("empty_root_2");
    fs::create_dir_all(&empty_root).expect("create empty_root");
    fs::create_dir_all(&empty_root_2).expect("create empty_root_2");

    let active_storage =
        TrackerStorage::init_standard(&active_proj, "ActiveProj").expect("init active_proj");
    let (_, active_bug) = active_storage
        .create_item(CreateItemInput::new(
            ItemType::Bug,
            "ActiveProj isolated sentinel bug",
        ))
        .expect("create active_proj bug");
    register_project_in(
        &cfg_dir,
        active_storage.project_root(),
        Some("ActiveProj"),
        vec![],
        true,
    )
    .expect("register active_proj as active");

    let mut server = McpServer::discover(Some(&empty_root)).with_registry_path(&cfg_dir);

    // (1) resolve_active_storage() returns Err(TrackerError::TrackerRootNotFound(_))
    let err = server
        .resolve_active_storage()
        .expect_err("explicit uninitialized root must not fall back to registry or CWD");
    assert!(
        matches!(err, TrackerError::TrackerRootNotFound(_)),
        "expected TrackerRootNotFound, got: {err:?}"
    );

    // (2) JSON-RPC tools/call list_items returns isError: true and does not expose active_proj or CWD items
    let list_items_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":70,"method":"tools/call","params":{"name":"list_items","arguments":{}}}"#,
        )
        .expect("list_items must return a JSON-RPC reply");
    let list_items_reply: Value =
        serde_json::from_str(&list_items_raw).expect("parse list_items reply");
    assert_eq!(
        list_items_reply["result"]["isError"], true,
        "expected isError: true for list_items on uninitialized explicit root, got: {list_items_reply}"
    );
    let list_items_text = list_items_reply["result"].to_string();
    assert!(
        !list_items_text.contains(&active_bug.manifest.item.id)
            && !list_items_text.contains("ActiveProj isolated sentinel bug"),
        "list_items error must not leak active_proj items: {list_items_reply}"
    );
    assert_eq!(
        list_items_reply["result"]["structuredContent"]["status"], "error",
        "list_items error must report status=error: {list_items_reply}"
    );
    assert!(
        list_items_reply["result"]["structuredContent"]
            .get("items")
            .is_none(),
        "list_items error must not expose items from active_proj or CWD: {list_items_reply}"
    );

    // (3) JSON-RPC resources/list contains only nebulous://projects
    let resources_raw = server
        .handle_raw_message(r#"{"jsonrpc":"2.0","id":71,"method":"resources/list","params":{}}"#)
        .expect("resources/list must return a JSON-RPC reply");
    let resources_reply: Value =
        serde_json::from_str(&resources_raw).expect("parse resources/list reply");
    let resources = resources_reply["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(
        resources.len(),
        1,
        "expected only nebulous://projects in resources/list, got: {resources_reply}"
    );
    assert_eq!(resources[0]["uri"], "nebulous://projects");

    // (4) JSON-RPC tools/call list_projects succeeds (isError: false)
    let list_projects_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":72,"method":"tools/call","params":{"name":"list_projects","arguments":{}}}"#,
        )
        .expect("list_projects must return a JSON-RPC reply");
    let list_projects_reply: Value =
        serde_json::from_str(&list_projects_raw).expect("parse list_projects reply");
    assert_eq!(
        list_projects_reply["result"]["isError"], false,
        "expected list_projects to succeed, got: {list_projects_reply}"
    );
    assert_eq!(
        list_projects_reply["result"]["structuredContent"]["active_project_id"],
        "activeproj"
    );

    // (5) After TrackerStorage::init_standard(&empty_root, "LateInit"), resolve_active_storage()
    // succeeds for empty_root and list_items reports total: 0
    TrackerStorage::init_standard(&empty_root, "LateInit").expect("late-init empty_root");
    let resolved = server
        .resolve_active_storage()
        .expect("resolve_active_storage should succeed after LateInit");
    let resolved_canon = fs::canonicalize(resolved.project_root()).expect("canon resolved root");
    let empty_canon = fs::canonicalize(&empty_root).expect("canon empty_root");
    assert_eq!(resolved_canon, empty_canon);

    let late_items_raw = server
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":73,"method":"tools/call","params":{"name":"list_items","arguments":{}}}"#,
        )
        .expect("list_items after LateInit must return a JSON-RPC reply");
    let late_items_reply: Value =
        serde_json::from_str(&late_items_raw).expect("parse late list_items reply");
    assert_eq!(
        late_items_reply["result"]["isError"], false,
        "expected list_items after LateInit to succeed, got: {late_items_reply}"
    );
    assert_eq!(
        late_items_reply["result"]["structuredContent"]["total"], 0,
        "expected total: 0 in LateInit tracker, got: {late_items_reply}"
    );

    // (6) On a second McpServer::discover(Some(&empty_root_2)).with_registry_path(&cfg_dir),
    // explicit switch_project (dry_run: false) to active_proj succeeds and allows list_items
    // to read active_proj
    let mut server2 = McpServer::discover(Some(&empty_root_2)).with_registry_path(&cfg_dir);
    let switch_raw = server2
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":74,"method":"tools/call","params":{"name":"switch_project","arguments":{"id_or_name":"ActiveProj","dry_run":false}}}"#,
        )
        .expect("switch_project must return a JSON-RPC reply");
    let switch_reply: Value =
        serde_json::from_str(&switch_raw).expect("parse switch_project reply");
    assert_eq!(
        switch_reply["result"]["isError"], false,
        "expected switch_project to succeed, got: {switch_reply}"
    );

    let switched_items_raw = server2
        .handle_raw_message(
            r#"{"jsonrpc":"2.0","id":75,"method":"tools/call","params":{"name":"list_items","arguments":{}}}"#,
        )
        .expect("list_items after switch_project must return a JSON-RPC reply");
    let switched_items_reply: Value =
        serde_json::from_str(&switched_items_raw).expect("parse switched list_items reply");
    assert_eq!(
        switched_items_reply["result"]["isError"], false,
        "expected list_items after switch_project to succeed, got: {switched_items_reply}"
    );
    assert_eq!(
        switched_items_reply["result"]["structuredContent"]["total"], 1,
        "expected total: 1 in switched active_proj, got: {switched_items_reply}"
    );
    assert_eq!(
        switched_items_reply["result"]["structuredContent"]["items"][0]["id"],
        active_bug.manifest.item.id
    );
}

#[test]
fn git_commit_documented_dry_run_enforces_prepare_validation() {
    let temp = tempfile::TempDir::new().expect("create temp dir");
    let root = temp.path().to_path_buf();
    let repo = git2::Repository::init(&root).expect("init git repo");
    let storage = TrackerStorage::init_standard(&root, "McpGitCommitDryRunValidationTest")
        .expect("init standard tracker");
    std::fs::write(root.join("notes.txt"), "initial notes\n").expect("write notes.txt");

    let mut index = repo.index().expect("open git index");
    index
        .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
        .expect("stage initial files");
    let tree_id = index.write_tree().expect("write initial tree");
    let tree = repo.find_tree(tree_id).expect("find initial tree");
    let sig = git2::Signature::now("testuser", "testuser@example.com")
        .expect("create placeholder git signature");
    let initial_head = repo
        .commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
        .expect("create initial commit");

    let mut server = McpServer::from_storage(storage);
    let created = server
        .call_tool(
            "create_item",
            serde_json::json!({
                "type": "bug",
                "title": "Existing item for git_commit_documented dry_run validation"
            }),
        )
        .expect("create_item should succeed");
    let valid_id = created["id"]
        .as_str()
        .expect("created item id must be a string")
        .to_string();

    let mut next_id = 80_u64;
    let mut call_commit = |arguments: Value| -> Value {
        let req_id = next_id;
        next_id += 1;
        let req = serde_json::json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "tools/call",
            "params": {
                "name": "git_commit_documented",
                "arguments": arguments
            }
        })
        .to_string();
        let raw = server
            .handle_raw_message(&req)
            .expect("tools/call must return a JSON-RPC reply");
        serde_json::from_str(&raw).expect("parse JSON-RPC reply")
    };

    // 1. tracker_only: true with paths: ["notes.txt"] -> isError: true (dry_run: true and omitted)
    for dry_run in [Some(true), None] {
        let mut args = serde_json::json!({
            "summary": "Update workspace notes cleanly",
            "tracker_only": true,
            "paths": ["notes.txt"]
        });
        if let Some(flag) = dry_run {
            args["dry_run"] = serde_json::json!(flag);
        }
        let reply = call_commit(args);
        assert_eq!(
            reply["result"]["isError"], true,
            "expected isError: true for tracker_only: true with workspace paths (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(repo.head().expect("read HEAD").target(), Some(initial_head));
    }

    // 2. tracker_only: false with paths: [] -> isError: true (dry_run: true and omitted)
    for dry_run in [Some(true), None] {
        let mut args = serde_json::json!({
            "summary": "Update workspace notes cleanly",
            "tracker_only": false,
            "paths": [],
            "item_id": valid_id
        });
        if let Some(flag) = dry_run {
            args["dry_run"] = serde_json::json!(flag);
        }
        let reply = call_commit(args);
        assert_eq!(
            reply["result"]["isError"], true,
            "expected isError: true for tracker_only: false with empty paths (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(repo.head().expect("read HEAD").target(), Some(initial_head));
    }

    // 3. tracker_only: false with unsafe path ["../outside.txt"] and nonexistent path ["does_not_exist.txt"] -> isError: true
    for bad_path in ["../outside.txt", "does_not_exist.txt"] {
        for dry_run in [Some(true), None] {
            let mut args = serde_json::json!({
                "summary": "Update workspace notes cleanly",
                "tracker_only": false,
                "paths": [bad_path],
                "item_id": valid_id
            });
            if let Some(flag) = dry_run {
                args["dry_run"] = serde_json::json!(flag);
            }
            let reply = call_commit(args);
            assert_eq!(
                reply["result"]["isError"], true,
                "expected isError: true for path '{bad_path}' (dry_run={dry_run:?}), got: {reply}"
            );
            assert_eq!(repo.head().expect("read HEAD").target(), Some(initial_head));
        }
    }

    // 4. tracker_only: false, paths: ["notes.txt"], missing item_id (default require_item_id: true) -> isError: true
    for dry_run in [Some(true), None] {
        let mut args = serde_json::json!({
            "summary": "Update workspace notes cleanly",
            "tracker_only": false,
            "paths": ["notes.txt"]
        });
        if let Some(flag) = dry_run {
            args["dry_run"] = serde_json::json!(flag);
        }
        let reply = call_commit(args);
        assert_eq!(
            reply["result"]["isError"], true,
            "expected isError: true for workspace commit missing item_id (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(repo.head().expect("read HEAD").target(), Some(initial_head));
    }

    // 5. tracker_only: false, paths: ["notes.txt"], item_id: valid_id, short summary "short" (default min_summary_length: 12) -> isError: true
    for dry_run in [Some(true), None] {
        let mut args = serde_json::json!({
            "summary": "short",
            "tracker_only": false,
            "paths": ["notes.txt"],
            "item_id": valid_id
        });
        if let Some(flag) = dry_run {
            args["dry_run"] = serde_json::json!(flag);
        }
        let reply = call_commit(args);
        assert_eq!(
            reply["result"]["isError"], true,
            "expected isError: true for short summary under min_summary_length (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(repo.head().expect("read HEAD").target(), Some(initial_head));
    }

    // 6. Valid workspace commit preview -> isError: false, structuredContent.dry_run == true, HEAD unchanged
    for dry_run in [Some(true), None] {
        let mut args = serde_json::json!({
            "summary": "Update workspace notes cleanly",
            "tracker_only": false,
            "paths": ["notes.txt"],
            "item_id": valid_id
        });
        if let Some(flag) = dry_run {
            args["dry_run"] = serde_json::json!(flag);
        }
        let reply = call_commit(args);
        assert_eq!(
            reply["result"]["isError"], false,
            "expected isError: false for valid workspace dry_run preview (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(
            reply["result"]["structuredContent"]["dry_run"], true,
            "expected structuredContent.dry_run == true (dry_run={dry_run:?}), got: {reply}"
        );
        assert_eq!(
            repo.head().expect("read HEAD").target(),
            Some(initial_head),
            "HEAD must remain identical to initial commit throughout dry_run validation"
        );
    }
}

#[test]
fn mcp_list_stages_set_active_stage_and_move_item_stage_flow() {
    let temp = tempfile::TempDir::new().expect("tempdir");
    let proj_root = temp.path().join("proj");
    let storage = TrackerStorage::init_standard(&proj_root, "ProjStage").expect("init storage");
    let (_, created_item) = storage
        .create_item(
            CreateItemInput::new(ItemType::Task, "Stage carryover task")
                .with_phase("pre_production"),
        )
        .expect("create TASK-0001 in pre_production");
    assert_eq!(created_item.manifest.item.id, "TASK-0001");

    let mut server = McpServer::from_storage(TrackerStorage::new(&proj_root));
    let mut next_id = 100_u64;
    let mut call_tool = |name: &str, arguments: Value| -> Value {
        let req_id = next_id;
        next_id += 1;
        let req = serde_json::json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": arguments
            }
        })
        .to_string();
        let raw = server
            .handle_raw_message(&req)
            .expect("tools/call must return a JSON-RPC reply");
        serde_json::from_str(&raw).expect("parse JSON-RPC reply")
    };

    // 1. list_stages returns active_phase == "pre_production", total == 3, pre_production total_items == 1.
    let list_reply = call_tool("list_stages", serde_json::json!({}));
    assert_eq!(list_reply["result"]["isError"], false, "{list_reply}");
    let list_sc = &list_reply["result"]["structuredContent"];
    assert_eq!(list_sc["active_phase"], "pre_production");
    assert_eq!(list_sc["total"], 3);
    let pre_stage = list_sc["phases"]
        .as_array()
        .expect("phases array")
        .iter()
        .find(|p| p["id"] == "pre_production")
        .expect("pre_production phase");
    assert_eq!(pre_stage["active"], true);
    assert_eq!(pre_stage["total_items"], 1);

    // 2. set_active_stage dry_run default (omitted -> true) previews transition without writing to disk.
    let dry_switch = call_tool(
        "set_active_stage",
        serde_json::json!({ "stage": "prod", "complete_previous": true }),
    );
    assert_eq!(dry_switch["result"]["isError"], false, "{dry_switch}");
    let dry_switch_sc = &dry_switch["result"]["structuredContent"];
    assert_eq!(dry_switch_sc["dry_run"], true);
    assert_eq!(dry_switch_sc["previous_phase"], "pre_production");
    assert_eq!(dry_switch_sc["active_phase"], "pre_production");
    assert_eq!(dry_switch_sc["would_switch_to"], "production");
    assert_eq!(
        dry_switch_sc["would_complete_previous_phase"],
        "pre_production"
    );
    assert_eq!(dry_switch_sc["would_create_canonical_phase"], false);

    let disk_project = storage.read_project().expect("read project.toml");
    assert_eq!(disk_project.project.active_phase, "pre_production");
    let disk_pre = storage
        .read_phase("pre_production")
        .expect("read pre_production phase.toml");
    assert_eq!(disk_pre.phase.status, backend_core::PhaseStatus::InProgress);

    // 3. set_active_stage with unknown stage returns NotFound (isError: true).
    let bad_stage = call_tool(
        "set_active_stage",
        serde_json::json!({ "stage": "no_such_stage" }),
    );
    assert_eq!(bad_stage["result"]["isError"], true, "{bad_stage}");
    assert!(
        bad_stage["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .contains("no_such_stage"),
        "expected NotFound error mentioning no_such_stage, got: {bad_stage}"
    );

    // 4. set_active_stage with dry_run: false switches active_phase and completes previous stage.
    let real_switch = call_tool(
        "set_active_stage",
        serde_json::json!({ "stage": "prod", "complete_previous": true, "dry_run": false }),
    );
    assert_eq!(real_switch["result"]["isError"], false, "{real_switch}");
    let real_switch_sc = &real_switch["result"]["structuredContent"];
    assert_eq!(real_switch_sc["dry_run"], false);
    assert_eq!(real_switch_sc["previous_phase"], "pre_production");
    assert_eq!(real_switch_sc["active_phase"], "production");
    assert_eq!(real_switch_sc["completed_previous_phase"], "pre_production");

    let list_after_switch = call_tool("list_stages", serde_json::json!({}));
    assert_eq!(list_after_switch["result"]["isError"], false);
    let stages_after = list_after_switch["result"]["structuredContent"]["phases"]
        .as_array()
        .expect("phases array");
    let pre_after = stages_after
        .iter()
        .find(|p| p["id"] == "pre_production")
        .expect("pre_production");
    assert_eq!(pre_after["status"], "completed");
    assert_eq!(pre_after["active"], false);
    let prod_after = stages_after
        .iter()
        .find(|p| p["id"] == "production")
        .expect("production");
    assert_eq!(prod_after["active"], true);

    // 5. move_item_stage dry_run default previews move without modifying disk; unknown item_id & target_stage return NotFound.
    let dry_move = call_tool(
        "move_item_stage",
        serde_json::json!({ "item_id": "TASK-0001", "target_stage": "prod" }),
    );
    assert_eq!(dry_move["result"]["isError"], false, "{dry_move}");
    let dry_move_sc = &dry_move["result"]["structuredContent"];
    assert_eq!(dry_move_sc["dry_run"], true);
    assert_eq!(dry_move_sc["id"], "TASK-0001");
    assert_eq!(dry_move_sc["item_id"], "TASK-0001");
    assert_eq!(dry_move_sc["from_phase"], "pre_production");
    assert_eq!(dry_move_sc["to_phase"], "production");
    assert_eq!(dry_move_sc["would_move"], true);
    assert_eq!(
        storage
            .locate_item("TASK-0001")
            .expect("TASK-0001 still on disk")
            .phase_id,
        "pre_production"
    );

    let missing_item = call_tool(
        "move_item_stage",
        serde_json::json!({ "item_id": "TASK-9999", "target_stage": "prod" }),
    );
    assert_eq!(missing_item["result"]["isError"], true, "{missing_item}");

    let missing_target = call_tool(
        "move_item_stage",
        serde_json::json!({ "item_id": "TASK-0001", "target_stage": "no_such_stage" }),
    );
    assert_eq!(
        missing_target["result"]["isError"], true,
        "{missing_target}"
    );

    // 6. move_item_stage with dry_run: false moves TASK-0001 to production and updates stage totals.
    let real_move = call_tool(
        "move_item_stage",
        serde_json::json!({ "item_id": "TASK-0001", "target_stage": "prod", "dry_run": false }),
    );
    assert_eq!(real_move["result"]["isError"], false, "{real_move}");
    let real_move_sc = &real_move["result"]["structuredContent"];
    assert_eq!(real_move_sc["dry_run"], false);
    assert_eq!(real_move_sc["id"], "TASK-0001");
    assert_eq!(real_move_sc["item_id"], "TASK-0001");
    assert_eq!(real_move_sc["from_phase"], "pre_production");
    assert_eq!(real_move_sc["to_phase"], "production");

    let list_after_move = call_tool("list_stages", serde_json::json!({}));
    assert_eq!(list_after_move["result"]["isError"], false);
    let stages_final = list_after_move["result"]["structuredContent"]["phases"]
        .as_array()
        .expect("phases array");
    let pre_final = stages_final
        .iter()
        .find(|p| p["id"] == "pre_production")
        .expect("pre_production");
    assert_eq!(pre_final["total_items"], 0);
    let prod_final = stages_final
        .iter()
        .find(|p| p["id"] == "production")
        .expect("production");
    assert_eq!(prod_final["total_items"], 1);
}
