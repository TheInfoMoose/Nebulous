//! STEP-11 credential hygiene: no key files on disk, HTTPS-only PATs, redacted remote URLs,
//! local-only account binding, and MCP refusal of raw PATs.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use backend_core::{
    fetch_repo_with_auth, git_credential, git_credential_for_remote, nebulous_config_dir,
    purge_legacy_ssh_cache, redact_url_userinfo, GitAuthMaterial, GitAuthRequest, KeyPairManager,
    McpServer, SecureStorage, TrackerError, TrackerStorage, Zeroizing, LEGACY_SSH_CACHE_DIR_NAME,
};
use git2::{CredentialType, Repository};
use serde_json::json;
use ssh_key::{
    private::{Ed25519Keypair, KeypairData},
    LineEnding, PrivateKey,
};
use tempfile::TempDir;

const SECRET_PAT: &str = "ghp_step11_never_send_me";

static CONFIG_DIR_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct ConfigDirEnvRestore {
    prev: Option<std::ffi::OsString>,
    prev_disable_keyring: Option<Option<std::ffi::OsString>>,
}

impl ConfigDirEnvRestore {
    fn capture_ambient(_lock: &std::sync::MutexGuard<'static, ()>) -> Self {
        Self {
            prev: std::env::var_os("NEBULOUS_CONFIG_DIR"),
            prev_disable_keyring: Some(std::env::var_os("NEBULOUS_DISABLE_KEYRING")),
        }
    }

    fn set_locked(
        value: impl AsRef<std::ffi::OsStr>,
        _lock: &std::sync::MutexGuard<'static, ()>,
    ) -> Self {
        let prev = std::env::var_os("NEBULOUS_CONFIG_DIR");
        std::env::set_var("NEBULOUS_CONFIG_DIR", value);
        Self {
            prev,
            prev_disable_keyring: None,
        }
    }

    fn set_vault_only_locked(
        value: impl AsRef<std::ffi::OsStr>,
        _lock: &std::sync::MutexGuard<'static, ()>,
    ) -> Self {
        let prev = std::env::var_os("NEBULOUS_CONFIG_DIR");
        let prev_disable_keyring = std::env::var_os("NEBULOUS_DISABLE_KEYRING");
        std::env::set_var("NEBULOUS_CONFIG_DIR", value);
        std::env::set_var("NEBULOUS_DISABLE_KEYRING", "1");
        Self {
            prev,
            prev_disable_keyring: Some(prev_disable_keyring),
        }
    }
}

impl Drop for ConfigDirEnvRestore {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var("NEBULOUS_CONFIG_DIR", v),
            None => std::env::remove_var("NEBULOUS_CONFIG_DIR"),
        }
        if let Some(prev_disable) = &self.prev_disable_keyring {
            match prev_disable {
                Some(v) => std::env::set_var("NEBULOUS_DISABLE_KEYRING", v),
                None => std::env::remove_var("NEBULOUS_DISABLE_KEYRING"),
            }
        }
    }
}

struct ConfigDirEnvGuard {
    // Dropped before `_lock` so env vars are restored while the mutex is still held.
    _restore: ConfigDirEnvRestore,
    _lock: std::sync::MutexGuard<'static, ()>,
}

impl ConfigDirEnvGuard {
    fn set(value: impl AsRef<std::ffi::OsStr>) -> Self {
        let lock = CONFIG_DIR_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let restore = ConfigDirEnvRestore::set_locked(value, &lock);
        Self {
            _restore: restore,
            _lock: lock,
        }
    }

    fn set_vault_only(value: impl AsRef<std::ffi::OsStr>) -> Self {
        let lock = CONFIG_DIR_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let restore = ConfigDirEnvRestore::set_vault_only_locked(value, &lock);
        Self {
            _restore: restore,
            _lock: lock,
        }
    }
}

fn init_tracker_repo(root: &Path, remote_url: &str) -> TrackerStorage {
    let storage = TrackerStorage::init(root, "CredHygiene", "01_core_engine", "Core Engine")
        .expect("should init tracker");
    let repo = Repository::init(root).expect("should init repo");
    repo.remote("origin", remote_url)
        .expect("should add remote");
    storage
}

#[test]
fn redact_url_userinfo_strips_credentials() {
    let cases = [
        (
            "https://user:ghp_secret@github.com/org/repo.git",
            "https://github.com/org/repo.git",
        ),
        (
            "https://ghp_secret@github.com/org/repo.git",
            "https://github.com/org/repo.git",
        ),
        (
            "http://u:p@127.0.0.1:8080/r?x=1",
            "http://127.0.0.1:8080/r?x=1",
        ),
        ("ssh://git@host:22/org/repo", "ssh://host:22/org/repo"),
        (
            "https://github.com/org/repo.git",
            "https://github.com/org/repo.git",
        ),
        ("git@github.com:org/repo.git", "git@github.com:org/repo.git"),
        ("/srv/git/bare.git", "/srv/git/bare.git"),
        // `@` after the authority (in the path) is not userinfo.
        ("https://host/org/a@b", "https://host/org/a@b"),
    ];
    for (input, expected) in cases {
        assert_eq!(redact_url_userinfo(input), expected, "input: {input}");
    }
}

#[test]
fn git_status_and_mcp_never_return_url_userinfo() {
    let dir = TempDir::new().unwrap();
    let storage = init_tracker_repo(
        dir.path(),
        &format!("https://x-access-token:{SECRET_PAT}@github.com/org/repo.git"),
    );

    let status = storage.git_status().expect("git_status");
    assert_eq!(
        status.remote_url.as_deref(),
        Some("https://github.com/org/repo.git")
    );
    let serialized = serde_json::to_string(&status).unwrap();
    assert!(!serialized.contains(SECRET_PAT));
    assert!(!serialized.contains("x-access-token"));
    assert!(!serialized.contains('@'));

    let mut server = McpServer::new(Some(TrackerStorage::new(dir.path())));
    let mcp_status = server
        .call_tool("git_status", json!({}))
        .expect("MCP git_status");
    let mcp_serialized = mcp_status.to_string();
    assert!(!mcp_serialized.contains(SECRET_PAT));
    assert!(!mcp_serialized.contains("x-access-token"));
    assert_eq!(
        mcp_status["remote_url"].as_str(),
        Some("https://github.com/org/repo.git")
    );
}

#[test]
fn mcp_git_tools_refuse_raw_pats_and_unbound_accounts() {
    let dir = TempDir::new().unwrap();
    let _storage = init_tracker_repo(dir.path(), "https://github.com/org/repo.git");
    let mut server = McpServer::new(Some(TrackerStorage::new(dir.path())));

    for tool in ["git_fetch", "git_pull", "git_push", "git_sync"] {
        let err = server
            .call_tool(tool, json!({ "pat": SECRET_PAT }))
            .expect_err("raw PAT over MCP must be refused");
        assert!(
            err.to_string().contains("not accepted over MCP"),
            "{tool}: {err}"
        );
    }

    // A key file path as auth_override is rejected before any network or vault access.
    let key_path = dir.path().join("id_ed25519");
    std::fs::write(&key_path, "not really a key").unwrap();
    let err = server
        .call_tool(
            "git_fetch",
            json!({ "auth_override": key_path.to_str().unwrap() }),
        )
        .expect_err("file-path auth_override must be rejected");
    assert!(err.to_string().contains("auth_override"), "{err}");
}

#[test]
fn pat_is_offered_only_to_https_urls() {
    let auth = GitAuthMaterial {
        pat: Some(Zeroizing::new(SECRET_PAT.to_string())),
        ..GitAuthMaterial::default()
    };
    let user_pass = CredentialType::USER_PASS_PLAINTEXT;

    assert!(git_credential(&auth, "https://github.com/org/repo.git", None, user_pass).is_ok());
    assert!(git_credential(&auth, "HTTPS://github.com/org/repo.git", None, user_pass).is_ok());
    for url in [
        "http://github.com/org/repo.git",
        "git://github.com/org/repo.git",
        "ssh://git@github.com/org/repo.git",
        "file:///srv/repo.git",
    ] {
        let err = git_credential(&auth, url, None, user_pass)
            .err()
            .unwrap_or_else(|| panic!("PAT must not be offered to {url}"));
        assert!(err.message().contains("https://"), "{url}: {err}");
    }
}

/// Minimal HTTP server that answers every request with `401 Basic` and records request heads.
fn spawn_basic_auth_challenge_server() -> (String, Arc<Mutex<Vec<String>>>, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let (req_t, stop_t) = (Arc::clone(&requests), Arc::clone(&stop));

    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !stop_t.load(Ordering::SeqCst) && Instant::now() < deadline {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(Duration::from_millis(10));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut head = Vec::new();
            let mut buf = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => head.extend_from_slice(&buf[..n]),
                }
            }
            req_t
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&head).into_owned());
            let _ = stream.write_all(
                b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"neb\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });

    (
        format!("http://127.0.0.1:{port}/org/repo.git"),
        requests,
        stop,
    )
}

#[test]
fn http_remote_never_receives_pat() {
    let (url, requests, stop) = spawn_basic_auth_challenge_server();
    let dir = TempDir::new().unwrap();
    let repo = Repository::init(dir.path()).unwrap();
    repo.remote("origin", &url).unwrap();

    let auth = GitAuthMaterial {
        pat: Some(Zeroizing::new(SECRET_PAT.to_string())),
        ..GitAuthMaterial::default()
    };
    let result = fetch_repo_with_auth(dir.path(), "origin", "main", auth);
    stop.store(true, Ordering::SeqCst);
    assert!(result.is_err(), "fetch against a 401 server must fail");

    let seen = requests.lock().unwrap().clone();
    assert!(!seen.is_empty(), "the test server must have been contacted");
    for req in &seen {
        assert!(
            !req.to_ascii_lowercase().contains("authorization:"),
            "http:// remote received credentials: {req}"
        );
        assert!(!req.contains(SECRET_PAT));
    }
}

#[test]
fn vault_ssh_key_is_used_from_memory_and_ssh_cache_is_never_created() {
    let dir = TempDir::new().unwrap();
    let manager = KeyPairManager::vault_only(dir.path().join("vault")).unwrap();
    let record = manager
        .generate_ed25519_keypair("cred/hygiene", None)
        .unwrap();

    let _env_lock = CONFIG_DIR_ENV_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let global_cache = nebulous_config_dir().join(LEGACY_SSH_CACHE_DIR_NAME);
    let global_cache_existed = global_cache.exists();

    let auth = GitAuthMaterial {
        ssh_keypair: Some(record),
        ..GitAuthMaterial::default()
    };
    for allowed in [
        CredentialType::SSH_KEY,
        CredentialType::SSH_MEMORY,
        CredentialType::SSH_KEY | CredentialType::SSH_MEMORY,
    ] {
        assert!(
            git_credential(
                &auth,
                "ssh://git@example.com/org/repo",
                Some("git"),
                allowed
            )
            .is_ok(),
            "vault key must be usable from memory for {allowed:?}"
        );
    }

    assert!(!dir
        .path()
        .join("vault")
        .join(LEGACY_SSH_CACHE_DIR_NAME)
        .exists());
    if !global_cache_existed {
        assert!(
            !global_cache.exists(),
            "credential callback must never create {}",
            global_cache.display()
        );
    }
}

#[test]
fn legacy_ssh_cache_is_purged_when_the_vault_opens() {
    let dir = TempDir::new().unwrap();
    let cfg = dir.path().join("cfg");
    let cache = cfg.join(LEGACY_SSH_CACHE_DIR_NAME);
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(
        cache.join("nebulous_origin"),
        "-----BEGIN OPENSSH PRIVATE KEY-----",
    )
    .unwrap();

    let _vault = SecureStorage::vault_only(&cfg).expect("open vault");
    assert!(!cache.exists(), "ssh_cache must be purged on startup");

    // Idempotent when absent.
    assert!(!purge_legacy_ssh_cache(&cfg).unwrap());
}

#[test]
fn vault_only_manager_does_not_fall_back_to_global_keyring_store() {
    let dir = TempDir::new().unwrap();
    let repo_dir = dir.path().join("repo");
    std::fs::create_dir_all(&repo_dir).unwrap();
    let storage = init_tracker_repo(&repo_dir, "https://example.com/org/repo.git");

    let global_cfg = dir.path().join("global_cfg");
    let global_store = SecureStorage::vault_only(&global_cfg).expect("global vault_only store");
    let seeded_pat = "ghp_global_fallback_should_not_leak";
    global_store
        .store_secret("testuser/isolated", seeded_pat)
        .expect("seed global PAT");
    let _env_guard = ConfigDirEnvGuard::set(&global_cfg);
    assert_eq!(
        nebulous_config_dir(),
        global_cfg,
        "NEBULOUS_CONFIG_DIR must resolve to global_cfg"
    );
    assert_eq!(
        SecureStorage::vault_only(&global_cfg)
            .expect("reopen global vault_only store")
            .get_secret_string("testuser/isolated")
            .expect("read seeded global PAT"),
        seeded_pat,
        "seeded global PAT lookup path must be live"
    );

    let vault_dir = dir.path().join("vault");
    let manager = KeyPairManager::vault_only(&vault_dir).expect("vault_only manager");
    assert!(
        !manager.storage().uses_keyring(),
        "vault_only manager must not enable OS keyring"
    );

    storage
        .bind_credential_account_in(manager.storage().config_dir(), "testuser/isolated")
        .expect("bind credential account in isolated vault dir");

    let resolved = storage
        .resolve_git_auth_with_manager(Some(&manager), &GitAuthRequest::default())
        .expect("resolve_git_auth_with_manager");
    assert!(
        resolved.pat.is_none(),
        "vault_only manager without a stored PAT must not fall back to global keyring store"
    );
}

#[test]
fn pat_is_pinned_to_configured_https_remote_host_and_port() {
    let auth = GitAuthMaterial {
        pat: Some(Zeroizing::new(SECRET_PAT.to_string())),
        ..GitAuthMaterial::default()
    };
    let user_pass = CredentialType::USER_PASS_PLAINTEXT;
    let configured = Some("https://git.example.com/org/repo.git");

    for accepted in [
        "https://GIT.EXAMPLE.COM/org/repo.git",
        "https://git.example.com:443/org/repo.git",
        "https://testuser@git.example.com/org/other.git",
    ] {
        assert!(
            git_credential_for_remote(&auth, configured, accepted, None, user_pass).is_ok(),
            "PAT should be accepted for matching host/port {accepted}"
        );
    }

    for rejected in [
        "https://evil.example.com/org/repo.git",
        "https://sub.git.example.com/org/repo.git",
        "https://git.example.com:8443/org/repo.git",
        "http://git.example.com/org/repo.git",
    ] {
        let err = git_credential_for_remote(&auth, configured, rejected, None, user_pass)
            .err()
            .unwrap_or_else(|| panic!("PAT must be rejected for mismatched target {rejected}"));
        let msg = err.message().to_ascii_lowercase();
        assert!(
            msg.contains("host mismatch") || msg.contains("configured"),
            "{rejected}: unexpected error message: {err}"
        );
    }

    // Bracketed IPv6 literal with explicit port.
    let ipv6_configured = Some("https://[::1]:8443/org/repo.git");
    assert!(git_credential_for_remote(
        &auth,
        ipv6_configured,
        "HTTPS://[::1]:8443/org/repo.git",
        None,
        user_pass
    )
    .is_ok());
    assert!(git_credential_for_remote(
        &auth,
        ipv6_configured,
        "https://[::1]:443/org/repo.git",
        None,
        user_pass
    )
    .is_err());
}

fn spawn_static_http_server(
    response: String,
) -> (String, u16, Arc<Mutex<Vec<String>>>, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let (req_t, stop_t) = (Arc::clone(&requests), Arc::clone(&stop));

    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !stop_t.load(Ordering::SeqCst) && Instant::now() < deadline {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(Duration::from_millis(10));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut head = Vec::new();
            let mut buf = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => head.extend_from_slice(&buf[..n]),
                }
            }
            req_t
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&head).into_owned());
            let _ = stream.write_all(response.as_bytes());
        }
    });

    (
        format!("http://127.0.0.1:{port}/org/repo.git"),
        port,
        requests,
        stop,
    )
}

#[test]
fn fetch_disables_cross_host_redirects() {
    let (_target_url, target_port, target_requests, target_stop) = spawn_static_http_server(
        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
    );
    let redirect_response = format!(
        "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{target_port}/org/repo.git\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    let (_origin_ip_url, origin_port, origin_requests, origin_stop) =
        spawn_static_http_server(redirect_response);
    // Use `localhost` for origin so the `127.0.0.1` Location header is a cross-host redirect
    // (`libgit2`'s `RemoteRedirect::None` compares hostnames case-insensitively).
    let origin_url = format!("http://localhost:{origin_port}/org/repo.git");

    let dir = TempDir::new().unwrap();
    let repo = Repository::init(dir.path()).unwrap();
    repo.remote("origin", &origin_url).unwrap();

    let result = fetch_repo_with_auth(dir.path(), "origin", "main", GitAuthMaterial::default());
    origin_stop.store(true, Ordering::SeqCst);
    target_stop.store(true, Ordering::SeqCst);

    assert!(
        result.is_err(),
        "fetch against a 302 redirect must fail when redirects are disabled"
    );
    assert!(
        !origin_requests.lock().unwrap().is_empty(),
        "origin server must have been contacted"
    );
    assert!(
        target_requests.lock().unwrap().is_empty(),
        "redirect target must receive zero requests"
    );
}

#[test]
fn ssh_remote_falls_back_to_ssh_when_pat_is_present() {
    let dir = TempDir::new().unwrap();
    let manager = KeyPairManager::vault_only(dir.path().join("vault")).unwrap();
    let record = manager
        .generate_ed25519_keypair("testuser/ssh", None)
        .unwrap();

    let auth = GitAuthMaterial {
        pat: Some(Zeroizing::new(SECRET_PAT.to_string())),
        ssh_keypair: Some(record),
        ..GitAuthMaterial::default()
    };

    let cred = git_credential_for_remote(
        &auth,
        Some("ssh://git@example.com/org/repo.git"),
        "ssh://git@example.com/org/repo.git",
        Some("git"),
        CredentialType::USER_PASS_PLAINTEXT | CredentialType::SSH_MEMORY | CredentialType::SSH_KEY,
    )
    .expect("SSH remote must fall back to SSH keypair even when PAT is present");
    let cred_type_bits = u32::try_from(i64::from(cred.credtype()))
        .expect("git credential type bitmask must be non-negative");
    let cred_type = CredentialType::from_bits_truncate(cred_type_bits);
    assert!(
        cred_type.intersects(CredentialType::SSH_MEMORY | CredentialType::SSH_KEY),
        "expected SSH credential, got {cred_type:?}"
    );

    let err = git_credential_for_remote(
        &auth,
        Some("http://example.com/org/repo.git"),
        "http://example.com/org/repo.git",
        None,
        CredentialType::USER_PASS_PLAINTEXT,
    )
    .err()
    .expect("PAT must not be sent over non-HTTPS http:// remote");
    assert!(
        err.message().contains("https://"),
        "expected non-HTTPS PAT refusal, got: {err}"
    );
}

#[test]
fn import_ssh_keypair_with_policy_guards_passphrase_stripping() {
    let dir = TempDir::new().unwrap();
    let manager = KeyPairManager::vault_only(dir.path().join("vault")).unwrap();

    let unencrypted_key = PrivateKey::new(
        KeypairData::Ed25519(Ed25519Keypair::from_seed(&[0x42u8; 32])),
        "testuser@example.com",
    )
    .expect("build test ed25519 key");
    let unenc_pem = unencrypted_key
        .to_openssh(LineEnding::LF)
        .expect("serialize unencrypted test key");
    struct TestCryptoRng;

    impl ssh_key::rand_core::TryRng for TestCryptoRng {
        type Error = std::convert::Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(rand::RngCore::next_u32(&mut rand::rngs::OsRng))
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(rand::RngCore::next_u64(&mut rand::rngs::OsRng))
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, dst);
            Ok(())
        }
    }

    impl ssh_key::rand_core::TryCryptoRng for TestCryptoRng {}

    let enc_pem = unencrypted_key
        .encrypt(&mut TestCryptoRng, "test-passphrase")
        .expect("encrypt test key")
        .to_openssh(LineEnding::LF)
        .expect("serialize encrypted test key");

    let err = manager
        .import_ssh_keypair_with_policy("testuser/strict", &enc_pem, Some("test-passphrase"), false)
        .expect_err("encrypted key must be refused when allow_strip_passphrase is false");
    assert!(
        matches!(err, TrackerError::ValidationError(_)),
        "expected ValidationError, got: {err:?}"
    );
    assert!(
        !manager.has_ssh_keypair("testuser/strict"),
        "refused key import must not persist key material"
    );

    let stripped = manager
        .import_ssh_keypair_with_policy("testuser/strict", &enc_pem, Some("test-passphrase"), true)
        .expect("encrypted key should import when allow_strip_passphrase is true");
    assert!(
        stripped.passphrase_stripped,
        "record from encrypted import must report passphrase_stripped == true"
    );
    assert_eq!(stripped.comment.as_deref(), Some("testuser@example.com"));
    assert!(manager.has_ssh_keypair("testuser/strict"));
    assert!(
        !manager
            .get_ssh_keypair("testuser/strict")
            .expect("get stored key")
            .passphrase_stripped,
        "get_ssh_keypair reads must report passphrase_stripped == false"
    );

    let plain = manager
        .import_ssh_keypair_with_policy("testuser/plain", &unenc_pem, None, false)
        .expect("unencrypted key should import when allow_strip_passphrase is false");
    assert!(
        !plain.passphrase_stripped,
        "unencrypted key import must report passphrase_stripped == false"
    );
    assert_eq!(plain.comment.as_deref(), Some("testuser@example.com"));
}

#[test]
fn git_auth_material_keeps_pat_zeroizing_and_redacts_debug() {
    let auth = GitAuthMaterial {
        pat: Some(Zeroizing::new(SECRET_PAT.to_string())),
        ..GitAuthMaterial::default()
    };
    assert!(auth.has_pat());
    let debug_output = format!("{auth:?}");
    assert!(
        debug_output.contains("<REDACTED>"),
        "Debug output must redact pat: {debug_output}"
    );
    assert!(
        !debug_output.contains(SECRET_PAT),
        "Debug output must never expose secret PAT: {debug_output}"
    );
}

#[test]
fn auth_override_matching_cwd_entry_is_accepted() {
    let cwd = std::env::current_dir().expect("read current_dir");
    let cwd_name = std::fs::read_dir(&cwd)
        .expect("list current_dir")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .find(|name| {
            !name.is_empty()
                && !name.starts_with('.')
                && !name.starts_with('/')
                && !name.starts_with('~')
                && !name.contains("..")
                && !name
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || c == '\\' || c == ':')
        })
        .expect("process CWD must contain at least one entry with a valid account-name syntax");
    assert!(
        Path::new(&cwd_name).exists(),
        "selected account name '{cwd_name}' must exist in process CWD"
    );

    let dir = TempDir::new().unwrap();
    let repo_dir = dir.path().join("repo");
    std::fs::create_dir_all(&repo_dir).unwrap();
    let storage = init_tracker_repo(&repo_dir, "https://example.com/org/repo.git");

    let vault_dir = dir.path().join("vault");
    let manager = KeyPairManager::vault_only(&vault_dir).expect("vault_only manager");
    manager
        .generate_ed25519_keypair(&cwd_name, None)
        .expect("generate keypair under CWD-matching account name");
    storage
        .bind_credential_account_in(manager.storage().config_dir(), &cwd_name)
        .expect("bind CWD-matching account name");

    // git_sync::select_credential_account must accept the bound account without probing CWD.
    let resolved = storage
        .resolve_git_auth_with_manager(Some(&manager), &GitAuthRequest::with_account(&cwd_name))
        .expect("resolve_git_auth_with_manager must accept bound account matching CWD entry");
    assert!(
        resolved.ssh_keypair.is_some(),
        "expected SSH keypair to be resolved for bound account '{cwd_name}'"
    );

    // MCP mcp_auth_request (via git_fetch dry_run) must accept the CWD-matching account name.
    let mut server = McpServer::new(Some(TrackerStorage::new(&repo_dir)));
    let dry_run = server
        .call_tool(
            "git_fetch",
            json!({ "auth_override": cwd_name, "dry_run": true }),
        )
        .expect("MCP git_fetch dry_run must accept account name matching CWD entry");
    assert_eq!(dry_run["dry_run"], true);

    // Path-like inputs must still be rejected by syntax in both MCP and git_sync.
    for path_like in ["/tmp/key", "./id_ed25519", "../key", "~/key"] {
        let mcp_err = server
            .call_tool(
                "git_fetch",
                json!({ "auth_override": path_like, "dry_run": true }),
            )
            .expect_err(&format!("MCP must reject path-like input '{path_like}'"));
        assert!(
            mcp_err.to_string().contains("auth_override"),
            "MCP error for '{path_like}' must mention auth_override: {mcp_err}"
        );

        let sync_err = storage
            .resolve_git_auth_with_manager(Some(&manager), &GitAuthRequest::with_account(path_like))
            .expect_err(&format!(
                "resolve_git_auth_with_manager must reject path-like input '{path_like}'"
            ));
        assert!(
            sync_err.to_string().contains("auth_override"),
            "git_sync error for '{path_like}' must mention auth_override: {sync_err}"
        );
    }
}

fn generate_test_openssh_key_pems(seed: u8, passphrase: &str) -> (String, String) {
    struct TestCryptoRng;

    impl ssh_key::rand_core::TryRng for TestCryptoRng {
        type Error = std::convert::Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(rand::RngCore::next_u32(&mut rand::rngs::OsRng))
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(rand::RngCore::next_u64(&mut rand::rngs::OsRng))
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, dst);
            Ok(())
        }
    }

    impl ssh_key::rand_core::TryCryptoRng for TestCryptoRng {}

    let unencrypted_key = PrivateKey::new(
        KeypairData::Ed25519(Ed25519Keypair::from_seed(&[seed; 32])),
        "testuser@example.com",
    )
    .expect("build test ed25519 key");
    let unenc_pem = unencrypted_key
        .to_openssh(LineEnding::LF)
        .expect("serialize unencrypted test key")
        .to_string();
    let enc_pem = unencrypted_key
        .encrypt(&mut TestCryptoRng, passphrase)
        .expect("encrypt test key")
        .to_openssh(LineEnding::LF)
        .expect("serialize encrypted test key")
        .to_string();
    (unenc_pem, enc_pem)
}

#[test]
fn import_ssh_key_file_with_policy_guards_passphrase_stripping() {
    let dir = TempDir::new().unwrap();
    let manager = KeyPairManager::vault_only(dir.path().join("vault")).unwrap();
    let (unenc_pem, enc_pem) = generate_test_openssh_key_pems(0x43, "test-passphrase");

    let enc_path = dir.path().join("id_ed25519_enc");
    let unenc_path = dir.path().join("id_ed25519_plain");
    std::fs::write(&enc_path, &enc_pem).expect("write encrypted test key file");
    std::fs::write(&unenc_path, &unenc_pem).expect("write unencrypted test key file");

    let err = manager
        .import_ssh_key_file_with_policy(
            "testuser/file_strict",
            &enc_path,
            Some("test-passphrase"),
            false,
        )
        .expect_err("encrypted key file must be refused when allow_strip_passphrase is false");
    assert!(
        matches!(err, TrackerError::ValidationError(_)),
        "expected ValidationError, got: {err:?}"
    );
    assert!(
        err.to_string().contains("allow_strip_passphrase"),
        "error must mention allow_strip_passphrase, got: {err}"
    );
    assert!(
        !manager.has_ssh_keypair("testuser/file_strict"),
        "refused key file import must not persist key material"
    );

    let stripped = manager
        .import_ssh_key_file_with_policy(
            "testuser/file_strict",
            &enc_path,
            Some("test-passphrase"),
            true,
        )
        .expect("encrypted key file should import when allow_strip_passphrase is true");
    assert!(
        stripped.passphrase_stripped,
        "record from encrypted file import must report passphrase_stripped == true"
    );
    assert_eq!(stripped.comment.as_deref(), Some("testuser@example.com"));
    assert!(manager.has_ssh_keypair("testuser/file_strict"));

    let plain = manager
        .import_ssh_key_file_with_policy("testuser/file_plain", &unenc_path, None, false)
        .expect("unencrypted key file should import when allow_strip_passphrase is false");
    assert!(
        !plain.passphrase_stripped,
        "unencrypted key file import must report passphrase_stripped == false"
    );
    assert_eq!(plain.comment.as_deref(), Some("testuser@example.com"));
    assert!(manager.has_ssh_keypair("testuser/file_plain"));
}

#[test]
fn tracker_storage_import_ssh_keypair_with_policy_guards_passphrase_stripping() {
    struct KeypairCleanupGuard<'a>(&'a TrackerStorage);
    impl Drop for KeypairCleanupGuard<'_> {
        fn drop(&mut self) {
            if let Ok(manager) = self.0.keypair_manager() {
                if manager.has_ssh_keypair("testuser/policy_storage") {
                    if let Err(err) = self.0.delete_ssh_keypair() {
                        eprintln!("cleanup failed for testuser/policy_storage: {err}");
                    }
                }
            }
        }
    }

    let dir = TempDir::new().unwrap();
    let cfg_dir = dir.path().join("cfg");
    let repo_dir = dir.path().join("repo");
    std::fs::create_dir_all(&repo_dir).unwrap();

    let _env_guard = ConfigDirEnvGuard::set_vault_only(&cfg_dir);
    let storage = init_tracker_repo(&repo_dir, "https://example.com/org/repo.git");
    storage
        .bind_credential_account("testuser/policy_storage")
        .expect("bind reserved test account");
    assert!(
        !storage
            .keypair_manager()
            .expect("keypair_manager")
            .storage()
            .uses_keyring(),
        "policy storage test must stay isolated from the host OS keyring"
    );
    if storage
        .keypair_manager()
        .expect("keypair_manager")
        .has_ssh_keypair("testuser/policy_storage")
    {
        storage
            .delete_ssh_keypair()
            .expect("pre-cleanup stale test keypair");
    }
    let _cleanup = KeypairCleanupGuard(&storage);

    let (unenc_pem, enc_pem) = generate_test_openssh_key_pems(0x44, "test-passphrase");

    let err = storage
        .import_ssh_keypair_with_policy(&enc_pem, Some("test-passphrase"), false)
        .expect_err("encrypted key must be refused when allow_strip_passphrase is false");
    assert!(
        matches!(err, TrackerError::ValidationError(_)),
        "expected ValidationError, got: {err:?}"
    );
    assert!(
        err.to_string().contains("allow_strip_passphrase"),
        "error must mention allow_strip_passphrase, got: {err}"
    );
    assert!(
        !storage
            .keypair_manager()
            .expect("keypair_manager")
            .has_ssh_keypair("testuser/policy_storage"),
        "refused storage key import must not persist key material"
    );

    let stripped = storage
        .import_ssh_keypair_with_policy(&enc_pem, Some("test-passphrase"), true)
        .expect("encrypted key should import when allow_strip_passphrase is true");
    assert!(
        stripped.passphrase_stripped,
        "record from encrypted storage import must report passphrase_stripped == true"
    );
    assert_eq!(stripped.comment.as_deref(), Some("testuser@example.com"));
    assert!(storage
        .keypair_manager()
        .expect("keypair_manager")
        .has_ssh_keypair("testuser/policy_storage"));

    let plain = storage
        .import_ssh_keypair_with_policy(&unenc_pem, None, false)
        .expect("unencrypted key should import when allow_strip_passphrase is false");
    assert!(
        !plain.passphrase_stripped,
        "unencrypted storage import must report passphrase_stripped == false"
    );
    assert_eq!(plain.comment.as_deref(), Some("testuser@example.com"));

    storage.delete_ssh_keypair().expect("cleanup test keypair");
}

#[test]
fn config_dir_env_guard_set_vault_only_restores_disable_keyring() {
    let dir = TempDir::new().unwrap();
    let cfg_dir = dir.path().join("cfg");
    let expected_cfg_dir = Some(cfg_dir.as_os_str().to_os_string());

    {
        let lock = CONFIG_DIR_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _ambient_restore = ConfigDirEnvRestore::capture_ambient(&lock);
        let prior_config_dir = std::env::var_os("NEBULOUS_CONFIG_DIR");

        // Case (a): NEBULOUS_DISABLE_KEYRING starts unset (None).
        std::env::remove_var("NEBULOUS_DISABLE_KEYRING");
        assert_eq!(std::env::var_os("NEBULOUS_DISABLE_KEYRING"), None);
        {
            let _guard = ConfigDirEnvRestore::set_vault_only_locked(&cfg_dir, &lock);
            assert_eq!(
                std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
                Some(std::ffi::OsString::from("1")),
                "NEBULOUS_DISABLE_KEYRING must be set to \"1\" while vault-only guard is live"
            );
            assert_eq!(
                std::env::var_os("NEBULOUS_CONFIG_DIR"),
                expected_cfg_dir,
                "NEBULOUS_CONFIG_DIR must be set to cfg_dir while vault-only guard is live"
            );
            assert!(
                !SecureStorage::new()
                    .expect("SecureStorage::new")
                    .uses_keyring(),
                "SecureStorage::new must not use OS keyring while vault-only guard is live"
            );
        }
        assert_eq!(
            std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
            None,
            "NEBULOUS_DISABLE_KEYRING must be removed on drop when previously unset"
        );
        assert_eq!(
            std::env::var_os("NEBULOUS_CONFIG_DIR"),
            prior_config_dir,
            "NEBULOUS_CONFIG_DIR must be restored to its prior state after drop"
        );

        // Case (b): NEBULOUS_DISABLE_KEYRING starts set to "0".
        std::env::set_var("NEBULOUS_DISABLE_KEYRING", "0");
        assert_eq!(
            std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
            Some(std::ffi::OsString::from("0"))
        );
        {
            let _guard = ConfigDirEnvRestore::set_vault_only_locked(&cfg_dir, &lock);
            assert_eq!(
                std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
                Some(std::ffi::OsString::from("1")),
                "NEBULOUS_DISABLE_KEYRING must be set to \"1\" while vault-only guard is live"
            );
            assert_eq!(
                std::env::var_os("NEBULOUS_CONFIG_DIR"),
                expected_cfg_dir,
                "NEBULOUS_CONFIG_DIR must be set to cfg_dir while vault-only guard is live"
            );
            assert!(
                !SecureStorage::new()
                    .expect("SecureStorage::new")
                    .uses_keyring(),
                "SecureStorage::new must not use OS keyring while vault-only guard is live"
            );
        }
        assert_eq!(
            std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
            Some(std::ffi::OsString::from("0")),
            "NEBULOUS_DISABLE_KEYRING must be restored to \"0\" after drop"
        );
        assert_eq!(
            std::env::var_os("NEBULOUS_CONFIG_DIR"),
            prior_config_dir,
            "NEBULOUS_CONFIG_DIR must be restored to its prior state after drop"
        );
    }

    // Smoke-check the locking entry point directly after releasing the outer guard/lock.
    {
        let _guard = ConfigDirEnvGuard::set_vault_only(&cfg_dir);
        assert_eq!(
            std::env::var_os("NEBULOUS_DISABLE_KEYRING"),
            Some(std::ffi::OsString::from("1")),
            "NEBULOUS_DISABLE_KEYRING must be set to \"1\" while ConfigDirEnvGuard::set_vault_only is live"
        );
        assert!(
            !SecureStorage::new()
                .expect("SecureStorage::new")
                .uses_keyring(),
            "SecureStorage::new must not use OS keyring while ConfigDirEnvGuard::set_vault_only is live"
        );
    }
}
