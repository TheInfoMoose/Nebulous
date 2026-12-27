use std::path::{Path, PathBuf};

use crate::models::time::today_date_string;
use git2::{
    build::CheckoutBuilder, BranchType, Cred, CredentialType, FetchOptions, Index, IndexAddOption,
    IndexEntry, IndexTime, Oid, PushOptions, RemoteCallbacks, Repository, Signature, Status,
    StatusOptions, Tree,
};
use serde::{Deserialize, Serialize};

use crate::crypto::{
    nebulous_config_dir, KeyPairManager, SecureStorage, SshKeyPairRecord, Zeroizing,
};
use crate::error::{Result, TrackerError};
pub use crate::models::project::CommitPolicyConfig;
use crate::models::registry::{credential_accounts_for_root_in, validate_credential_account_name};
use crate::models::PreviousFix;
use crate::storage::atomic::is_temp_atomic_path;
use crate::storage::{normalize_relative_path_str, TrackerStorage};
use crate::workflow::lifecycle::now_rfc3339;

/// OS keyring service identifier for Nebulous Personal Access Tokens (PATs).
pub const KEYRING_SERVICE: &str = "nebulous-tracker";

/// Summary of the Git repository state relevant to the workspace and `.tracker/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitRepoStatus {
    pub head_short_sha: Option<String>,
    pub branch: Option<String>,
    pub remote_url: Option<String>,
    pub ahead_count: usize,
    pub behind_count: usize,
    pub tracker_dirty: bool,
    pub workspace_dirty: bool,
    pub dirty_tracker_files: Vec<String>,
    pub dirty_workspace_files: Vec<String>,
}

/// Input parameters for [`TrackerStorage::git_commit_documented`].
///
/// Commits are `.tracker/`-only by default. Workspace files are committed only when
/// `tracker_only == false` **and** each file or directory is listed explicitly in `paths`;
/// untracked files are staged only when their exact path is listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentedCommitInput {
    /// Linked work item ID (`BUG-XXXX`, `FEAT-XXXX` or `TASK-XXXX`).
    /// Required for workspace code commits when `commit_policy.require_item_id` is `true`.
    #[serde(default)]
    pub item_id: Option<String>,
    /// Optional domain scope ID override. When omitted and `item_id` is set, resolved from the item's scope.
    #[serde(default)]
    pub scope_id: Option<String>,
    /// Concise summary of the commit.
    #[serde(default)]
    pub summary: String,
    /// Optional extended commit body or agent notes.
    #[serde(default)]
    pub body: Option<String>,
    /// When `true` (the default), stages only `.tracker/` files. When `false`, stages `.tracker/`
    /// plus the explicitly listed workspace `paths` (which must be non-empty).
    #[serde(default = "default_tracker_only")]
    pub tracker_only: bool,
    /// Explicit project-root-relative file or directory paths to stage alongside `.tracker/`.
    /// Glob metacharacters (`* ? [ ] { }`), absolute paths, and `..` segments are rejected.
    /// Directories stage only changes to already-tracked files.
    #[serde(default)]
    pub paths: Vec<String>,
    /// When `true`, an empty commit (no staged changes relative to `HEAD`) returns
    /// `Ok(DocumentedCommitOutcome { nothing_to_commit: true, .. })` without creating a commit
    /// or mutating `.tracker/` / `.git/index`. Defaults to `false` (strict `ValidationError`).
    #[serde(default)]
    pub allow_empty_ok: bool,
}

fn default_tracker_only() -> bool {
    true
}

impl Default for DocumentedCommitInput {
    fn default() -> Self {
        Self {
            item_id: None,
            scope_id: None,
            summary: String::new(),
            body: None,
            tracker_only: true,
            paths: Vec::new(),
            allow_empty_ok: false,
        }
    }
}

impl DocumentedCommitInput {
    /// Creates a new `.tracker/`-only `DocumentedCommitInput` with `summary`.
    /// Use [`Self::with_paths`] to include explicit workspace files.
    pub fn new(summary: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            ..Self::default()
        }
    }

    /// Creates a new `.tracker/`-only `DocumentedCommitInput` linked to `item_id` with `summary`.
    /// Use [`Self::with_paths`] to include explicit workspace files.
    pub fn for_item(item_id: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            item_id: Some(item_id.into()),
            summary: summary.into(),
            ..Self::default()
        }
    }

    /// Creates a new `.tracker/`-only `DocumentedCommitInput`.
    pub fn tracker_only(summary: impl Into<String>) -> Self {
        Self::new(summary)
    }

    pub fn with_item_id(mut self, item_id: impl Into<String>) -> Self {
        self.item_id = Some(item_id.into());
        self
    }

    pub fn with_scope(mut self, scope_id: impl Into<String>) -> Self {
        self.scope_id = Some(scope_id.into());
        self
    }

    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn with_tracker_only(mut self, tracker_only: bool) -> Self {
        self.tracker_only = tracker_only;
        self
    }

    /// Sets explicit workspace paths to stage; a non-empty list switches off `tracker_only`.
    pub fn with_paths<I, S>(mut self, paths: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.paths = paths.into_iter().map(Into::into).collect();
        if !self.paths.is_empty() {
            self.tracker_only = false;
        }
        self
    }

    pub fn with_allow_empty_ok(mut self, allow_empty_ok: bool) -> Self {
        self.allow_empty_ok = allow_empty_ok;
        self
    }
}

/// Outcome returned by [`TrackerStorage::git_pull_with_report`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitPullOutcome {
    /// `true` if remote commits were pulled into the working tree.
    pub updated: bool,
    /// Item IDs that exist in more than one item directory after the post-pull reconcile, or empty
    /// when nothing was pulled.
    pub duplicate_ids: Vec<String>,
}

/// Outcome returned by [`TrackerStorage::git_sync_with_report`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitSyncOutcome {
    /// Committed `.tracker/` short SHA, or current `HEAD` short SHA if nothing new was committed.
    pub sha: Option<String>,
    /// Item IDs that exist in more than one item directory after the post-pull reconcile, or empty
    /// when nothing was pulled.
    pub duplicate_ids: Vec<String>,
}

/// Outcome returned by [`TrackerStorage::git_commit_documented`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentedCommitOutcome {
    /// Final `HEAD` short SHA after committing (and amending `.tracker/` documentation if applicable).
    pub commit_sha: String,
    /// Short SHA recorded in `item.toml` (`history.previous_fixes`) and `desc.md`.
    pub recorded_fix_sha: String,
    /// Full formatted commit message.
    pub message: String,
    /// Linked item ID (`BUG-XXXX` / `FEAT-XXXX` / `TASK-XXXX`), if any.
    pub item_id: Option<String>,
    /// Resolved scope ID, if any.
    pub scope_id: Option<String>,
    /// Normalized workspace-relative paths changed in this commit.
    pub changed_files: Vec<String>,
    /// `true` if `item.toml` and `desc.md` were automatically updated and staged into the commit.
    pub documentation_updated: bool,
    /// `true` when `allow_empty_ok` short-circuited an empty commit without modifying Git or `.tracker/`.
    #[serde(default)]
    pub nothing_to_commit: bool,
}

impl DocumentedCommitOutcome {
    /// Returns the final `HEAD` short commit SHA.
    pub fn short_sha(&self) -> &str {
        &self.commit_sha
    }
}

/// Error returned by [`TrackerStorage::git_commit_documented_reporting_head`], recording whether
/// this call's own `advance_head_cas` already installed the commit on `HEAD` before a subsequent
/// step failed.
#[derive(Debug)]
pub(crate) struct DocumentedCommitError {
    pub(crate) error: TrackerError,
    pub(crate) advanced_head_sha: Option<String>,
}

/// Caller-supplied Git credential selection for fetch/pull/push/sync.
///
/// - `account`: a vault account name. It is honoured only when it is bound to this project in
///   the machine-local registry (`projects.toml`); file paths are always rejected.
/// - `pat`: an HTTPS Personal Access Token supplied out-of-band (stdin / `NEB_GIT_PAT`).
///   It is only ever offered to `https://` remotes.
#[derive(Clone, Default)]
pub struct GitAuthRequest {
    pub account: Option<String>,
    pub pat: Option<Zeroizing<String>>,
}

impl GitAuthRequest {
    /// Selects a locally bound vault account.
    pub fn with_account(account: impl Into<String>) -> Self {
        Self {
            account: Some(account.into()),
            pat: None,
        }
    }

    /// Supplies an HTTPS PAT (blank tokens are ignored).
    pub fn with_pat(pat: &str) -> Self {
        let trimmed = pat.trim();
        Self {
            account: None,
            pat: (!trimmed.is_empty()).then(|| Zeroizing::new(trimmed.to_string())),
        }
    }
}

impl std::fmt::Debug for GitAuthRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitAuthRequest")
            .field("account", &self.account)
            .field("pat", &self.pat.as_ref().map(|_| "<REDACTED>"))
            .finish()
    }
}

/// Resolved Git authentication material combining HTTPS PAT and SSH credentials
/// (`SecureStorage` / `KeyPairManager`, `~/.ssh/id_ed25519`, or `SSH_AUTH_SOCK`).
#[derive(Clone, Default)]
pub struct GitAuthMaterial {
    pub pat: Option<Zeroizing<String>>,
    pub ssh_keypair: Option<SshKeyPairRecord>,
    pub ssh_key_file: Option<(PathBuf, Option<PathBuf>)>,
    pub ssh_auth_sock: Option<String>,
}

impl std::fmt::Debug for GitAuthMaterial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitAuthMaterial")
            .field("pat", &self.pat.as_ref().map(|_| "<REDACTED>"))
            .field("ssh_keypair", &self.ssh_keypair)
            .field("ssh_key_file", &self.ssh_key_file)
            .field("ssh_auth_sock", &self.ssh_auth_sock)
            .finish()
    }
}

impl GitAuthMaterial {
    /// Returns `true` if an HTTPS PAT is available.
    pub fn has_pat(&self) -> bool {
        self.pat.as_deref().is_some_and(|t| !t.trim().is_empty())
    }

    /// Returns `true` if any SSH credential source (vault keypair, `~/.ssh` key file, or `SSH_AUTH_SOCK`) is available.
    pub fn has_ssh_credentials(&self) -> bool {
        self.ssh_keypair.is_some() || self.ssh_key_file.is_some() || self.ssh_auth_sock.is_some()
    }
}

/// Stores a Personal Access Token (PAT) for `project_name` in [`SecureStorage`] (OS keyring + AES-256-GCM vault).
pub fn store_pat_in_keyring(project_name: &str, token: &str) -> Result<()> {
    let account = normalize_keyring_account(project_name)?;
    let trimmed_token = token.trim();
    if trimmed_token.is_empty() {
        return Err(TrackerError::ValidationError(
            "Personal Access Token (PAT) must not be empty".to_string(),
        ));
    }

    SecureStorage::new()?.store_secret(&account, trimmed_token)
}

/// Retrieves a Personal Access Token (PAT) for `project_name` from [`SecureStorage`].
pub fn get_pat_from_keyring(project_name: &str) -> Result<String> {
    let account = normalize_keyring_account(project_name)?;
    SecureStorage::new()?.get_secret_string(&account)
}

/// Deletes a stored Personal Access Token (PAT) for `project_name` from [`SecureStorage`].
pub fn delete_pat_from_keyring(project_name: &str) -> Result<()> {
    let account = normalize_keyring_account(project_name)?;
    SecureStorage::new()?.delete_secret(&account)
}

fn normalize_keyring_account(project_name: &str) -> Result<String> {
    let trimmed = project_name.trim();
    if trimmed.is_empty() {
        return Err(TrackerError::ValidationError(
            "Project name for keyring account must not be empty".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Resolves the current `HEAD` commit short SHA for the Git repository containing `repo_path`.
pub fn head_short_sha(repo_path: impl AsRef<Path>) -> Result<String> {
    let repo = Repository::discover(repo_path.as_ref())?;
    head_short_sha_from_repo(&repo)
}

/// Resolves the current `HEAD` commit short SHA or returns `"uncommitted"` if the directory is
/// not inside a Git repository or has no commits yet.
pub fn head_short_sha_or_uncommitted(repo_path: impl AsRef<Path>) -> String {
    head_short_sha(repo_path).unwrap_or_else(|_| "uncommitted".to_string())
}

fn head_short_sha_from_repo(repo: &Repository) -> Result<String> {
    let head = repo.head()?;
    let commit = head.peel_to_commit()?;
    Ok(short_sha_for_oid(repo, commit.id()))
}

fn short_sha_for_oid(repo: &Repository, oid: Oid) -> String {
    if let Ok(commit) = repo.find_commit(oid) {
        if let Ok(buf) = commit.as_object().short_id() {
            if let Ok(s) = buf.as_str() {
                return s.to_string();
            }
        }
    }
    oid.to_string().chars().take(7).collect()
}

/// Inspects the Git status of the repository containing `repo_path`, computing dirty `.tracker/`
/// files, dirty workspace code files, remote URL, and `ahead_count` / `behind_count`.
pub fn repo_status(repo_path: impl AsRef<Path>) -> Result<GitRepoStatus> {
    let path = repo_path.as_ref();
    let (configured_remote, configured_branch) = TrackerStorage::discover(path)
        .ok()
        .and_then(|s| s.read_project().ok())
        .map(|p| (Some(p.git.remote), Some(p.git.branch)))
        .unwrap_or((None, None));

    repo_status_with_hints(
        path,
        configured_remote.as_deref(),
        configured_branch.as_deref(),
    )
}

fn repo_status_with_hints(
    repo_path: &Path,
    remote_hint: Option<&str>,
    branch_hint: Option<&str>,
) -> Result<GitRepoStatus> {
    let repo = Repository::discover(repo_path)?;
    let head_short_sha = head_short_sha_from_repo(&repo).ok();
    let head_branch = repo
        .head()
        .ok()
        .and_then(|h| h.shorthand().ok().map(str::to_string));
    let branch = head_branch
        .clone()
        .or_else(|| branch_hint.map(str::to_string));

    let remote_name = remote_hint
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("origin");

    let remote_url = repo
        .find_remote(remote_name)
        .or_else(|_| repo.find_remote("origin"))
        .ok()
        .and_then(|r| r.url().ok().map(redact_url_userinfo));

    let (ahead_count, behind_count) =
        compute_ahead_behind(&repo, remote_name, branch_hint, head_branch.as_deref());

    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false);

    let statuses = repo.statuses(Some(&mut opts))?;
    let mut dirty_tracker_files = Vec::new();
    let mut dirty_workspace_files = Vec::new();

    for entry in statuses.iter() {
        let st = entry.status();
        if st == Status::CURRENT || st.contains(Status::IGNORED) {
            continue;
        }
        let Ok(raw_path) = entry.path() else {
            continue;
        };
        let normalized = normalize_relative_path_str(raw_path);
        if normalized.is_empty() || is_temp_atomic_path(&normalized) {
            continue;
        }
        if is_tracker_relative_path(&normalized) {
            dirty_tracker_files.push(normalized);
        } else {
            dirty_workspace_files.push(normalized);
        }
    }

    dirty_tracker_files.sort();
    dirty_tracker_files.dedup();
    dirty_workspace_files.sort();
    dirty_workspace_files.dedup();

    Ok(GitRepoStatus {
        head_short_sha,
        branch,
        remote_url,
        ahead_count,
        behind_count,
        tracker_dirty: !dirty_tracker_files.is_empty(),
        workspace_dirty: !dirty_workspace_files.is_empty(),
        dirty_tracker_files,
        dirty_workspace_files,
    })
}

fn compute_ahead_behind(
    repo: &Repository,
    remote_name: &str,
    configured_branch: Option<&str>,
    head_branch: Option<&str>,
) -> (usize, usize) {
    let mut candidate_branches = Vec::new();
    if let Some(b) = head_branch
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "HEAD")
    {
        candidate_branches.push(b);
    }
    if let Some(b) = configured_branch.map(str::trim).filter(|s| !s.is_empty()) {
        if !candidate_branches.contains(&b) {
            candidate_branches.push(b);
        }
    }

    let local_oid = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_commit().ok())
        .map(|c| c.id())
        .or_else(|| {
            for b in &candidate_branches {
                if let Ok(r) = repo.find_reference(&format!("refs/heads/{b}")) {
                    if let Ok(c) = r.peel_to_commit() {
                        return Some(c.id());
                    }
                }
            }
            None
        });

    let Some(local_oid) = local_oid else {
        return (0, 0);
    };

    let mut upstream_oid = None;
    for b in &candidate_branches {
        let remote_ref = format!("refs/remotes/{remote_name}/{b}");
        if let Ok(r) = repo.find_reference(&remote_ref) {
            if let Ok(c) = r.peel_to_commit() {
                upstream_oid = Some(c.id());
                break;
            }
        }
    }

    if upstream_oid.is_none() {
        for b in &candidate_branches {
            if let Ok(local_branch) = repo.find_branch(b, BranchType::Local) {
                if let Ok(upstream) = local_branch.upstream() {
                    if let Ok(c) = upstream.get().peel_to_commit() {
                        upstream_oid = Some(c.id());
                        break;
                    }
                }
            }
        }
    }

    if upstream_oid.is_none() {
        if let Ok(fetch_head) = repo.find_reference("FETCH_HEAD") {
            if let Ok(c) = fetch_head.peel_to_commit() {
                upstream_oid = Some(c.id());
            }
        }
    }

    let Some(upstream_oid) = upstream_oid else {
        return (0, 0);
    };

    repo.graph_ahead_behind(local_oid, upstream_oid)
        .unwrap_or((0, 0))
}

/// Strips URL userinfo (`user[:password]@`) from `scheme://` URLs so tokens embedded in a
/// remote URL are never returned by `git_status`, the CLI, or MCP tools.
///
/// scp-style remotes (`git@host:org/repo`) carry only an SSH user name and are returned as-is.
pub fn redact_url_userinfo(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let authority_start = scheme_end + 3;
    let rest = &url[authority_start..];
    let authority_len = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_len];
    match authority.rfind('@') {
        Some(at) => format!(
            "{}{}{}",
            &url[..authority_start],
            &authority[at + 1..],
            &rest[authority_len..]
        ),
        None => url.to_string(),
    }
}

/// Parses an `https://` URL (case-insensitive scheme) into its normalized `(host, port)`.
///
/// Strips any `userinfo@` in the authority, handles bracketed IPv6 literals (`[::1]:8443`),
/// lowercases the host, and defaults the port to `443` when omitted. Returns `None` for
/// non-`https://` or malformed/empty-host URLs.
fn https_host_port(url: &str) -> Option<(String, u16)> {
    let trimmed = url.trim();
    let scheme = trimmed.get(..8)?;
    if !scheme.eq_ignore_ascii_case("https://") {
        return None;
    }
    let rest = &trimmed[8..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty()
        || authority
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return None;
    }
    let host_port = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };
    if host_port.is_empty() {
        return None;
    }

    if host_port.starts_with('[') {
        let close = host_port.find(']')?;
        let inner = &host_port[1..close];
        if inner.is_empty() || inner.contains(['[', ']']) {
            return None;
        }
        let host = host_port[..=close].to_ascii_lowercase();
        let after = &host_port[close + 1..];
        if after.is_empty() {
            Some((host, 443))
        } else if let Some(port_str) = after.strip_prefix(':') {
            if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let port = port_str.parse::<u16>().ok()?;
            (port != 0).then_some((host, port))
        } else {
            None
        }
    } else {
        if host_port.contains(['[', ']']) {
            return None;
        }
        if let Some((host, port_str)) = host_port.split_once(':') {
            if host.is_empty()
                || port_str.is_empty()
                || !port_str.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let port = port_str.parse::<u16>().ok()?;
            (port != 0).then_some((host.to_ascii_lowercase(), port))
        } else {
            Some((host_port.to_ascii_lowercase(), 443))
        }
    }
}

fn is_tracker_relative_path(path: &str) -> bool {
    path == ".tracker"
        || path.starts_with(".tracker/")
        || path.starts_with(".tracker\\")
        || path.contains("/.tracker/")
}

fn is_derived_tracker_index_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    normalized == ".tracker/project.toml"
        || (normalized.starts_with(".tracker/phases/")
            && (normalized.ends_with("/phase.toml") || normalized.ends_with("/scope.toml")))
}

const GLOB_METACHARS: [char; 6] = ['*', '?', '[', ']', '{', '}'];

fn contains_glob_metachar(path: &str) -> bool {
    path.contains(GLOB_METACHARS)
}

fn temp_atomic_filter(path: &Path, _matched_spec: &[u8]) -> i32 {
    if is_temp_atomic_path(&path.to_string_lossy()) {
        1
    } else {
        0
    }
}

/// Returns the repository working directory, rejecting bare repositories.
fn repo_workdir(repo: &Repository) -> Result<PathBuf> {
    repo.workdir().map(Path::to_path_buf).ok_or_else(|| {
        TrackerError::GitError("Repository has no working directory (bare repository)".to_string())
    })
}

/// Computes the repo-workdir-relative prefix of `project_root` (`""` when the project root is the
/// workdir itself), so pathspecs work for project roots nested inside a repository.
fn project_prefix(repo: &Repository, project_root: &Path) -> Result<String> {
    let workdir = repo_workdir(repo)?.canonicalize()?;
    let root = project_root.canonicalize()?;
    let rel = root.strip_prefix(&workdir).map_err(|_| {
        TrackerError::GitError(format!(
            "Project root '{}' is outside repository workdir '{}'",
            root.display(),
            workdir.display()
        ))
    })?;
    let prefix = normalize_relative_path_str(&rel.to_string_lossy());
    let prefix = if prefix == "." { String::new() } else { prefix };
    if contains_glob_metachar(&prefix) {
        return Err(TrackerError::GitError(format!(
            "Project root path '{prefix}' contains glob metacharacters and cannot be used as a pathspec"
        )));
    }
    Ok(prefix)
}

fn join_repo_path(prefix: &str, rel: &str) -> String {
    if prefix.is_empty() {
        rel.to_string()
    } else {
        format!("{prefix}/{rel}")
    }
}

/// Strips the project prefix from a repo-relative path, returning a project-relative path.
fn strip_repo_prefix<'a>(prefix: &str, repo_rel: &'a str) -> Option<&'a str> {
    if prefix.is_empty() {
        return Some(repo_rel);
    }
    repo_rel
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('/'))
}

/// Opens a dedicated repository handle whose index is a private in-memory [`Index`] seeded from
/// `parent_tree`. The user's on-disk staging area (`.git/index`) is never read or written: the
/// private index has no backing file, so it cannot be persisted by accident.
fn open_private_staging(
    workdir: &Path,
    parent_tree: Option<&Tree<'_>>,
) -> Result<(Repository, Index)> {
    let stage_repo = Repository::open(workdir)?;
    let mut index = Index::new()?;
    if let Some(tree) = parent_tree {
        index.read_tree(tree)?;
    }
    stage_repo.set_index(&mut index)?;
    Ok((stage_repo, index))
}

/// Stages every add/modify/delete under `<prefix>/.tracker` into the private `index`.
fn stage_tracker_dir(index: &mut Index, prefix: &str) -> Result<()> {
    let spec = join_repo_path(prefix, ".tracker");
    index.update_all([spec.as_str()], None)?;
    let mut filter_cb = temp_atomic_filter;
    index.add_all(
        [spec.as_str()],
        IndexAddOption::DEFAULT,
        Some(&mut filter_cb),
    )?;
    Ok(())
}

/// Stages an explicit workspace path (repo-relative) into the private `index`.
///
/// Files are added (even if untracked, because they were listed explicitly) or removed when
/// deleted. Directories only stage modifications/deletions of already-tracked files.
fn stage_explicit_path(index: &mut Index, workdir: &Path, repo_rel: &str) -> Result<()> {
    index.update_all([repo_rel], None)?;
    let abs = workdir.join(repo_rel);
    if let Ok(meta) = std::fs::symlink_metadata(&abs) {
        if meta.is_file() || meta.file_type().is_symlink() {
            index.add_path(Path::new(repo_rel))?;
        }
    }
    Ok(())
}

/// Lists repo-relative paths with any change (index, worktree, or untracked) under `spec`.
fn changed_paths_under(repo: &Repository, spec: &str) -> Result<Vec<String>> {
    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false)
        .pathspec(spec)?;
    let statuses = repo.statuses(Some(&mut opts))?;
    let mut out = Vec::new();
    for entry in statuses.iter() {
        if entry.status() == Status::CURRENT || entry.status().contains(Status::IGNORED) {
            continue;
        }
        if let Ok(p) = entry.path() {
            let norm = normalize_relative_path_str(p);
            if !norm.is_empty() && !is_temp_atomic_path(&norm) {
                out.push(norm);
            }
        }
    }
    Ok(out)
}

fn changed_files_between(
    repo: &Repository,
    old_tree: Option<&Tree<'_>>,
    new_tree: &Tree<'_>,
) -> Result<Vec<String>> {
    let diff = repo.diff_tree_to_tree(old_tree, Some(new_tree), None)?;
    let mut changed = Vec::new();
    for delta in diff.deltas() {
        for p in [delta.new_file().path(), delta.old_file().path()]
            .into_iter()
            .flatten()
        {
            let norm = normalize_relative_path_str(&p.to_string_lossy());
            if !norm.is_empty() && !is_temp_atomic_path(&norm) {
                changed.push(norm);
            }
        }
    }
    changed.sort();
    changed.dedup();
    Ok(changed)
}

struct IndexStatMetadata {
    ctime: IndexTime,
    mtime: IndexTime,
    dev: u32,
    ino: u32,
    uid: u32,
    gid: u32,
    file_size: u32,
}

fn index_stat_for_path(
    workdir: Option<&Path>,
    path: &Path,
    fallback_size: u32,
) -> IndexStatMetadata {
    let Some(meta) = workdir.and_then(|w| std::fs::symlink_metadata(w.join(path)).ok()) else {
        return IndexStatMetadata {
            ctime: IndexTime::new(0, 0),
            mtime: IndexTime::new(0, 0),
            dev: 0,
            ino: 0,
            uid: 0,
            gid: 0,
            file_size: fallback_size,
        };
    };

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        IndexStatMetadata {
            ctime: IndexTime::new(meta.ctime() as i32, meta.ctime_nsec() as u32),
            mtime: IndexTime::new(meta.mtime() as i32, meta.mtime_nsec() as u32),
            dev: meta.dev() as u32,
            ino: meta.ino() as u32,
            uid: meta.uid(),
            gid: meta.gid(),
            file_size: meta.len() as u32,
        }
    }

    #[cfg(not(unix))]
    {
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| IndexTime::new(d.as_secs() as i32, d.subsec_nanos()))
            .unwrap_or_else(|| IndexTime::new(0, 0));
        let ctime = meta
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| IndexTime::new(d.as_secs() as i32, d.subsec_nanos()))
            .unwrap_or(mtime);
        IndexStatMetadata {
            ctime,
            mtime,
            dev: 0,
            ino: 0,
            uid: 0,
            gid: 0,
            file_size: meta.len() as u32,
        }
    }
}

/// After a commit built from a private index, updates only the committed `paths` in the user's
/// on-disk index to match `tree` (`git commit --only` semantics). Every other index entry —
/// including pre-staged hunks in unrelated files — is left byte-identical. Without this the
/// user's index would still hold the pre-commit blobs and a later `git commit` would revert
/// Nebulous' commit.
fn sync_user_index_paths(repo: &Repository, tree: &Tree<'_>, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let workdir = repo.workdir();
    let mut index = repo.index()?;
    index.read(true)?;
    for p in paths {
        let path = Path::new(p);
        match tree.get_path(path) {
            Ok(entry) => {
                let blob_size = repo
                    .find_blob(entry.id())
                    .map(|b| b.size() as u32)
                    .unwrap_or(0);
                let stat = index_stat_for_path(workdir, path, blob_size);
                for stage in 1..=3 {
                    let _ = index.remove(path, stage);
                }
                index.add(&IndexEntry {
                    ctime: stat.ctime,
                    mtime: stat.mtime,
                    dev: stat.dev,
                    ino: stat.ino,
                    mode: entry.filemode() as u32,
                    uid: stat.uid,
                    gid: stat.gid,
                    file_size: stat.file_size,
                    id: entry.id(),
                    flags: 0,
                    flags_extended: 0,
                    path: p.as_bytes().to_vec(),
                })?;
            }
            Err(_) => {
                for stage in 0..=3 {
                    let _ = index.remove(path, stage);
                }
            }
        }
    }
    index.write()?;
    Ok(())
}

/// Resolves the branch `HEAD` points at and verifies it matches the configured `[git] branch`.
///
/// Errors when `HEAD` is detached or on a different branch, so pull/push never move or publish a
/// branch the user is not on.
fn checked_head_branch(repo: &Repository, configured_branch: &str) -> Result<String> {
    let head = repo.find_reference("HEAD")?;
    let target = head.symbolic_target()?.map(str::to_string).ok_or_else(|| {
        TrackerError::GitError(
            "HEAD is detached; check out the configured branch before pull/push".to_string(),
        )
    })?;
    let branch = target
        .strip_prefix("refs/heads/")
        .ok_or_else(|| TrackerError::GitError(format!("HEAD points at non-branch ref '{target}'")))?
        .to_string();
    let configured = configured_branch.trim();
    if !configured.is_empty() && configured != branch {
        return Err(TrackerError::GitError(format!(
            "HEAD is on branch '{branch}' but [git] branch is configured as '{configured}'; \
             check out '{configured}' or update project.toml before pull/push"
        )));
    }
    Ok(branch)
}

/// Stages all modified, added, and deleted files under `.tracker/` and creates a Git commit.
///
/// The commit tree is built from a private in-memory index; only the committed `.tracker/`
/// paths are refreshed in the user's index afterwards.
///
/// Returns `Ok(Some(short_sha))` if a new commit was created, or `Ok(None)` if `.tracker/` had
/// no changes to commit.
pub fn stage_and_commit_tracker(
    repo_path: impl AsRef<Path>,
    message: Option<&str>,
) -> Result<Option<String>> {
    stage_and_commit_tracker_with_pre_advance_hook(repo_path.as_ref(), message, |_| {})
}

fn stage_and_commit_tracker_with_pre_advance_hook(
    repo_path: &Path,
    message: Option<&str>,
    before_advance: impl FnOnce(&Repository),
) -> Result<Option<String>> {
    let status = repo_status(repo_path)?;
    if !status.tracker_dirty {
        return Ok(None);
    }

    let repo = Repository::discover(repo_path)?;
    let workdir = repo_workdir(&repo)?;
    let prefix = project_prefix(&repo, repo_path)?;
    let head_ref = repo.find_reference("HEAD")?;
    let initial_head_symbolic = head_ref.symbolic_target()?.map(str::to_string);
    let parent_commit = head_ref.peel_to_commit().ok();
    let parent_tree = parent_commit.as_ref().and_then(|p| p.tree().ok());

    let (_stage_repo, mut index) = open_private_staging(&workdir, parent_tree.as_ref())?;
    stage_tracker_dir(&mut index, &prefix)?;

    let tree_id = index.write_tree_to(&repo)?;
    let tree = repo.find_tree(tree_id)?;

    if let Some(ref parent) = parent_commit {
        if parent.tree_id() == tree_id {
            return Ok(None);
        }
    }

    let sig = resolve_signature(&repo)?;
    let commit_msg = message
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("chore(tracker): sync .tracker state");

    let parents: Vec<&git2::Commit<'_>> = parent_commit.iter().collect();
    let commit_oid = repo.commit(None, &sig, &sig, commit_msg, &tree, &parents)?;
    before_advance(&repo);
    advance_head_cas(
        &repo,
        initial_head_symbolic.as_deref(),
        parent_commit.as_ref().map(git2::Commit::id),
        commit_oid,
        commit_msg,
    )?;

    let committed = changed_files_between(&repo, parent_tree.as_ref(), &tree)?;
    sync_user_index_paths(&repo, &tree, &committed)?;

    Ok(Some(short_sha_for_oid(&repo, commit_oid)))
}

fn resolve_signature(repo: &Repository) -> Result<Signature<'static>> {
    if let Ok(sig) = repo.signature() {
        let name = sig.name().unwrap_or("Nebulous Tracker").to_string();
        let email = sig.email().unwrap_or("nebulous@localhost").to_string();
        if let Ok(owned) = Signature::now(&name, &email) {
            return Ok(owned);
        }
    }
    Ok(Signature::now("Nebulous Tracker", "nebulous@localhost")?)
}

fn resolve_effective_branch(repo: &Repository, configured_branch: &str) -> String {
    let trimmed = configured_branch.trim();
    if !trimmed.is_empty()
        && repo
            .find_reference(&format!("refs/heads/{trimmed}"))
            .is_ok()
    {
        return trimmed.to_string();
    }
    if let Ok(head) = repo.head() {
        if let Ok(shorthand) = head.shorthand() {
            if !shorthand.is_empty() && shorthand != "HEAD" {
                return shorthand.to_string();
            }
        }
    }
    if trimmed.is_empty() {
        "main".to_string()
    } else {
        trimmed.to_string()
    }
}

fn discover_local_ssh_key_files() -> Option<(PathBuf, Option<PathBuf>)> {
    let home = std::env::var("HOME")
        .ok()
        .or_else(|| std::env::var("USERPROFILE").ok())?;
    let ssh_dir = PathBuf::from(home).join(".ssh");
    for stem in ["id_ed25519", "id_rsa"] {
        let priv_path = ssh_dir.join(stem);
        if priv_path.is_file() {
            let pub_candidate = ssh_dir.join(format!("{stem}.pub"));
            let pub_path = if pub_candidate.is_file() {
                Some(pub_candidate)
            } else {
                None
            };
            return Some((priv_path, pub_path));
        }
    }
    None
}

/// Builds `git2::RemoteCallbacks` configured to supply a Personal Access Token (PAT) over HTTPS
/// or fallback SSH credentials when requested by the remote transport.
pub fn build_pat_callbacks<'a>(pat: Option<&'a str>) -> RemoteCallbacks<'a> {
    let auth = GitAuthMaterial {
        pat: pat
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| Zeroizing::new(t.to_string())),
        ssh_keypair: None,
        ssh_key_file: discover_local_ssh_key_files(),
        ssh_auth_sock: std::env::var("SSH_AUTH_SOCK")
            .ok()
            .filter(|s| !s.trim().is_empty()),
    };
    build_auth_callbacks(auth)
}

/// Builds `git2::RemoteCallbacks` capable of authenticating via HTTPS PAT (pinned to
/// `configured_remote_url`'s HTTPS host and port when provided) or SSH credentials
/// (`SecureStorage` / `KeyPairManager` OpenSSH keypair, `~/.ssh/id_ed25519`, or `SSH_AUTH_SOCK`).
pub fn build_auth_callbacks_for_remote<'a>(
    auth: GitAuthMaterial,
    configured_remote_url: Option<String>,
) -> RemoteCallbacks<'a> {
    let mut callbacks = RemoteCallbacks::new();
    let mut attempts: u8 = 0;

    callbacks.credentials(move |url, username_from_url, allowed_types| {
        attempts = attempts.saturating_add(1);
        if attempts > 5 {
            return Err(git2::Error::from_str(
                "Maximum Git authentication attempts exceeded",
            ));
        }
        git_credential_for_remote(
            &auth,
            configured_remote_url.as_deref(),
            url,
            username_from_url,
            allowed_types,
        )
    });

    callbacks
}

/// Builds `git2::RemoteCallbacks` capable of authenticating via HTTPS PAT or SSH credentials
/// (`SecureStorage` / `KeyPairManager` OpenSSH keypair, `~/.ssh/id_ed25519`, or `SSH_AUTH_SOCK`).
pub fn build_auth_callbacks<'a>(auth: GitAuthMaterial) -> RemoteCallbacks<'a> {
    build_auth_callbacks_for_remote(auth, None)
}

/// Produces one credential for a `libgit2` credential request.
///
/// - PATs are offered only to `https://` URLs.
/// - Vault SSH keys are handed to `libgit2` from memory only; no key material is written to disk.
pub fn git_credential(
    auth: &GitAuthMaterial,
    url: &str,
    username_from_url: Option<&str>,
    allowed_types: CredentialType,
) -> std::result::Result<Cred, git2::Error> {
    git_credential_for_remote(auth, None, url, username_from_url, allowed_types)
}

/// Produces one credential for a `libgit2` credential request, optionally pinning HTTPS PAT
/// delivery to the exact normalized host and port of `configured_remote_url`.
///
/// - When `configured_remote_url` is `Some(remote_url)`, `auth.pat` is offered only if both
///   `remote_url` and `url` are valid `https://` URLs with identical normalized `(host, port)`.
/// - Vault SSH keys are handed to `libgit2` from memory only; no key material is written to disk.
pub fn git_credential_for_remote(
    auth: &GitAuthMaterial,
    configured_remote_url: Option<&str>,
    url: &str,
    username_from_url: Option<&str>,
    allowed_types: CredentialType,
) -> std::result::Result<Cred, git2::Error> {
    if allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT) {
        if let Some(token) = auth.pat.as_deref().filter(|t| !t.trim().is_empty()) {
            match configured_remote_url {
                Some(remote_url) => {
                    if let Some(configured_hp) = https_host_port(remote_url) {
                        if https_host_port(url) == Some(configured_hp) {
                            let user = username_from_url.unwrap_or("x-access-token");
                            return Cred::userpass_plaintext(user, token);
                        }
                        return Err(git2::Error::from_str(
                            "Refusing to send Personal Access Token: host mismatch with configured https:// remote",
                        ));
                    }
                }
                None => {
                    if https_host_port(url).is_some() {
                        let user = username_from_url.unwrap_or("x-access-token");
                        return Cred::userpass_plaintext(user, token);
                    }
                }
            }
        }
    }

    if allowed_types.intersects(
        CredentialType::SSH_KEY | CredentialType::SSH_MEMORY | CredentialType::SSH_CUSTOM,
    ) {
        let ssh_user = username_from_url.unwrap_or("git");

        if let Some(ref record) = auth.ssh_keypair {
            if allowed_types.intersects(CredentialType::SSH_MEMORY | CredentialType::SSH_KEY) {
                if let Ok(cred) = Cred::ssh_key_from_memory(
                    ssh_user,
                    Some(&record.public_key_openssh),
                    record.private_key_openssh.as_str(),
                    None,
                ) {
                    return Ok(cred);
                }
            }
        }

        if let Some((ref priv_path, ref pub_path)) = auth.ssh_key_file {
            if let Ok(cred) = Cred::ssh_key(ssh_user, pub_path.as_deref(), priv_path, None) {
                return Ok(cred);
            }
        }

        if auth.ssh_auth_sock.is_some() {
            if let Ok(cred) = Cred::ssh_key_from_agent(ssh_user) {
                return Ok(cred);
            }
        }
    }

    if allowed_types.contains(CredentialType::USERNAME) {
        return Cred::username(username_from_url.unwrap_or("git"));
    }

    if allowed_types.contains(CredentialType::DEFAULT) {
        return Cred::default();
    }

    Err(git2::Error::from_str(
        if allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT) && auth.has_pat() {
            "No usable Git credentials: a Personal Access Token is only sent to https:// remotes"
        } else {
            "No usable Git credentials for this remote"
        },
    ))
}

fn is_auth_failure(err: &git2::Error) -> bool {
    if err.code() == git2::ErrorCode::Auth {
        return true;
    }
    let msg = err.message().to_ascii_lowercase();
    let auth_msg = msg.contains("auth")
        || msg.contains("credential")
        || msg.contains("401")
        || msg.contains("403")
        || msg.contains("unauthorized")
        || msg.contains("forbidden")
        || msg.contains("permission denied");
    if matches!(
        err.class(),
        git2::ErrorClass::Ssh | git2::ErrorClass::Http | git2::ErrorClass::Callback
    ) && auth_msg
    {
        return true;
    }
    msg.contains("maximum git authentication attempts exceeded")
        || msg.contains("no usable git credentials")
        || msg.contains("refusing to send personal access token")
}

/// Fetches `branch` from `remote_name` using [`GitAuthMaterial`] without modifying the working tree.
pub fn fetch_repo_with_auth(
    repo_path: impl AsRef<Path>,
    remote_name: &str,
    branch: &str,
    auth: GitAuthMaterial,
) -> Result<GitRepoStatus> {
    let path = repo_path.as_ref();
    let repo = Repository::discover(path)?;
    let effective_branch = resolve_effective_branch(&repo, branch);
    let mut remote = repo.find_remote(remote_name)?;
    let remote_url = remote.url().ok().map(str::to_string);
    let mut fetch_opts = FetchOptions::new();
    fetch_opts
        .follow_redirects(git2::RemoteRedirect::None)
        .remote_callbacks(build_auth_callbacks_for_remote(
            auth.clone(),
            remote_url.clone(),
        ));

    let tracking_refspec =
        format!("+refs/heads/{effective_branch}:refs/remotes/{remote_name}/{effective_branch}");
    if let Err(err) = remote.fetch(&[&tracking_refspec], Some(&mut fetch_opts), None) {
        if is_auth_failure(&err) {
            return Err(err.into());
        }
        let mut retry_opts = FetchOptions::new();
        retry_opts
            .follow_redirects(git2::RemoteRedirect::None)
            .remote_callbacks(build_auth_callbacks_for_remote(auth, remote_url));
        remote.fetch(&[&effective_branch], Some(&mut retry_opts), None)?;
    }

    if let Ok(fetch_head) = repo.find_reference("FETCH_HEAD") {
        if let Ok(fetch_commit) = repo.reference_to_annotated_commit(&fetch_head) {
            let remote_ref = format!("refs/remotes/{remote_name}/{effective_branch}");
            let _ = repo.reference(
                &remote_ref,
                fetch_commit.id(),
                true,
                "fetch update remote tracking ref",
            );
            if branch.trim() != effective_branch && !branch.trim().is_empty() {
                let configured_remote_ref = format!("refs/remotes/{remote_name}/{}", branch.trim());
                let _ = repo.reference(
                    &configured_remote_ref,
                    fetch_commit.id(),
                    true,
                    "fetch update configured remote tracking ref",
                );
            }
        }
    }

    repo_status_with_hints(path, Some(remote_name), Some(&effective_branch))
}

fn effective_push_remote_url(remote: &git2::Remote<'_>) -> Option<String> {
    remote
        .pushurl()
        .ok()
        .flatten()
        .or_else(|| remote.url().ok())
        .map(str::to_string)
}

/// Pushes HEAD's branch to `remote_name` using [`GitAuthMaterial`] (HTTPS PAT or SSH credentials).
///
/// Errors (without pushing) when HEAD is detached or not on the configured `branch`.
pub fn push_repo_with_auth(
    repo_path: impl AsRef<Path>,
    remote_name: &str,
    branch: &str,
    auth: GitAuthMaterial,
) -> Result<()> {
    let repo = Repository::discover(repo_path.as_ref())?;
    let head_branch = checked_head_branch(&repo, branch)?;
    let mut remote = repo.find_remote(remote_name)?;
    let remote_url = effective_push_remote_url(&remote);
    let mut push_opts = PushOptions::new();
    push_opts
        .follow_redirects(git2::RemoteRedirect::None)
        .remote_callbacks(build_auth_callbacks_for_remote(auth, remote_url));

    let refspec = format!("refs/heads/{head_branch}:refs/heads/{head_branch}");
    remote.push(&[&refspec], Some(&mut push_opts))?;

    // Update the local remote-tracking ref so ahead/behind counts immediately reflect the push
    if let Ok(local_ref) = repo.find_reference(&format!("refs/heads/{head_branch}")) {
        if let Ok(commit) = local_ref.peel_to_commit() {
            let remote_ref = format!("refs/remotes/{remote_name}/{head_branch}");
            let _ = repo.reference(
                &remote_ref,
                commit.id(),
                true,
                "push update remote tracking ref",
            );
        }
    }

    Ok(())
}

/// Fetches and merges (fast-forward or clean merge with automatic `.tracker/` derived index
/// conflict resolution) HEAD's branch from `remote_name` using [`GitAuthMaterial`].
///
/// Errors before fetching when HEAD is detached or not on the configured `branch`. Checkouts are
/// safe (never forced): local modifications that would be overwritten abort the pull.
pub fn pull_repo_with_auth(
    repo_path: impl AsRef<Path>,
    remote_name: &str,
    branch: &str,
    auth: GitAuthMaterial,
) -> Result<bool> {
    pull_repo_with_auth_with_pre_advance_hook(repo_path.as_ref(), remote_name, branch, auth, |_| {})
}

fn pull_repo_with_auth_with_pre_advance_hook(
    repo_path: &Path,
    remote_name: &str,
    branch: &str,
    auth: GitAuthMaterial,
    before_advance: impl FnOnce(&Repository),
) -> Result<bool> {
    let repo = Repository::discover(repo_path)?;
    // Refuse before touching any ref when HEAD is not on the configured branch.
    let head_branch = checked_head_branch(&repo, branch)?;
    let prefix = project_prefix(&repo, repo_path)?;
    let mut remote = repo.find_remote(remote_name)?;
    let remote_url = remote.url().ok().map(str::to_string);
    let mut fetch_opts = FetchOptions::new();
    fetch_opts
        .follow_redirects(git2::RemoteRedirect::None)
        .remote_callbacks(build_auth_callbacks_for_remote(auth, remote_url));

    remote.fetch(&[&head_branch], Some(&mut fetch_opts), None)?;

    let fetch_head = match repo.find_reference("FETCH_HEAD") {
        Ok(r) => r,
        Err(_) => return Ok(false),
    };
    let fetch_commit = repo.reference_to_annotated_commit(&fetch_head)?;
    let remote_tracking_ref = format!("refs/remotes/{remote_name}/{head_branch}");
    let _ = repo.reference(
        &remote_tracking_ref,
        fetch_commit.id(),
        true,
        "pull update remote tracking ref",
    );

    let (analysis, _) = repo.merge_analysis(&[&fetch_commit])?;

    if analysis.is_up_to_date() {
        return Ok(false);
    }

    // Before modifying HEAD, ensure no dirty workspace or `.tracker/` files collide with files
    // changed on the remote. Fail closed when the status check itself errors.
    let local_commit_opt = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let local_tree_opt = local_commit_opt.as_ref().and_then(|c| c.tree().ok());
    let remote_commit = repo.find_commit(fetch_commit.id())?;
    let remote_tree = remote_commit.tree()?;
    let status =
        repo_status_with_hints(repo_path, Some(remote_name), Some(&head_branch)).map_err(|e| {
            TrackerError::GitError(format!(
                "Refusing to pull: could not verify working tree is clean ({e})"
            ))
        })?;
    let dirty: Vec<&String> = status
        .dirty_workspace_files
        .iter()
        .chain(status.dirty_tracker_files.iter())
        .collect();
    if !dirty.is_empty() {
        let remote_changed = changed_files_between(&repo, local_tree_opt.as_ref(), &remote_tree)?;
        for norm in remote_changed {
            if dirty.iter().any(|d| **d == norm) {
                return Err(TrackerError::GitError(format!(
                    "Uncommitted local changes in '{norm}' would be overwritten by pull"
                )));
            }
        }
    }

    let refname = format!("refs/heads/{head_branch}");
    if analysis.is_fast_forward() {
        repo.checkout_tree(
            remote_tree.as_object(),
            Some(CheckoutBuilder::default().safe()),
        )?;
        // HEAD is symbolic to `refname` (verified above), so only that ref moves.
        match repo.find_reference(&refname) {
            Ok(mut r) => {
                r.set_target(fetch_commit.id(), "Fast-Forward pull")?;
            }
            Err(_) => {
                repo.reference(&refname, fetch_commit.id(), false, "Fast-Forward pull")?;
            }
        }
        return Ok(true);
    }

    if analysis.is_normal() {
        let head_commit = repo.reference_to_annotated_commit(&repo.head()?)?;
        let local_commit = repo.find_commit(head_commit.id())?;

        let mut index = repo.merge_commits(&local_commit, &remote_commit, None)?;
        let mut resolved_derived_index_conflict = false;
        if index.has_conflicts() {
            let mut resolutions = Vec::new();
            for conflict_res in index.conflicts()? {
                let conflict = conflict_res?;
                let candidate = conflict
                    .our
                    .as_ref()
                    .or(conflict.their.as_ref())
                    .or(conflict.ancestor.as_ref());
                let path_str = candidate
                    .and_then(|e| std::str::from_utf8(&e.path).ok())
                    .unwrap_or_default()
                    .to_string();

                if strip_repo_prefix(&prefix, &path_str).is_some_and(is_derived_tracker_index_path)
                {
                    if let Some(mut chosen) = conflict.our.or(conflict.their) {
                        chosen.flags = 0;
                        chosen.flags_extended = 0;
                        resolutions.push((path_str, chosen));
                        continue;
                    }
                }
                return Err(TrackerError::GitError(
                    "Merge conflicts detected while pulling remote branch".to_string(),
                ));
            }

            for (path_str, chosen) in resolutions {
                let p = Path::new(&path_str);
                let _ = index.remove(p, 1);
                let _ = index.remove(p, 2);
                let _ = index.remove(p, 3);
                index.add(&chosen)?;
                resolved_derived_index_conflict = true;
            }
        }

        let tree_id = index.write_tree_to(&repo)?;
        let tree = repo.find_tree(tree_id)?;
        let local_tree = local_commit.tree()?;
        // Safe checkout: libgit2 detects conflicts with local modifications before writing any
        // file, so on conflict nothing is written and HEAD is left untouched.
        repo.checkout_tree(tree.as_object(), Some(CheckoutBuilder::default().safe()))
            .map_err(|e| {
                TrackerError::GitError(format!(
                    "Pull aborted: merge result conflicts with local changes ({})",
                    e.message()
                ))
            })?;

        let commit_result: Result<(Oid, Vec<String>)> = (|| {
            let (final_tree_id, reconciled_paths) = if resolved_derived_index_conflict {
                let storage = TrackerStorage::discover(repo_path)?;
                storage.reconcile_indexes()?;
                // Stage only the reconciled derived indexes into a private index seeded from
                // the merge tree; unrelated local `.tracker/` edits stay uncommitted.
                let workdir = repo_workdir(&repo)?;
                let tracker_spec = join_repo_path(&prefix, ".tracker");
                let derived: Vec<String> = changed_paths_under(&repo, &tracker_spec)?
                    .into_iter()
                    .filter(|p| {
                        strip_repo_prefix(&prefix, p).is_some_and(is_derived_tracker_index_path)
                    })
                    .collect();
                let (_stage_repo, mut private_idx) = open_private_staging(&workdir, Some(&tree))?;
                for p in &derived {
                    stage_explicit_path(&mut private_idx, &workdir, p)?;
                }
                let reconciled_tree_id = private_idx.write_tree_to(&repo)?;
                if reconciled_tree_id != tree_id {
                    let reconciled_tree = repo.find_tree(reconciled_tree_id)?;
                    let reconciled = changed_files_between(&repo, Some(&tree), &reconciled_tree)?;
                    (reconciled_tree_id, reconciled)
                } else {
                    (tree_id, Vec::new())
                }
            } else {
                (tree_id, Vec::new())
            };

            let final_tree = repo.find_tree(final_tree_id)?;
            let sig = resolve_signature(&repo)?;
            let msg = format!("Merge remote-tracking branch '{remote_name}/{head_branch}'");
            let merge_commit_oid = repo.commit(
                None,
                &sig,
                &sig,
                &msg,
                &final_tree,
                &[&local_commit, &remote_commit],
            )?;
            before_advance(&repo);
            advance_head_cas(
                &repo,
                Some(refname.as_str()),
                Some(local_commit.id()),
                merge_commit_oid,
                &msg,
            )?;
            Ok((final_tree_id, reconciled_paths))
        })();

        let (final_tree_id, reconciled_paths) = match commit_result {
            Ok(res) => res,
            Err(err) => {
                if let Err(rollback_err) = rollback_merge_checkout(
                    &repo,
                    &local_tree,
                    &tree,
                    &prefix,
                    resolved_derived_index_conflict,
                ) {
                    return Err(TrackerError::GitError(format!(
                        "{err}; rollback of merge checkout also failed: {rollback_err}"
                    )));
                }
                return Err(err);
            }
        };

        let final_tree = repo.find_tree(final_tree_id)?;
        sync_user_index_paths(&repo, &final_tree, &reconciled_paths)?;

        return Ok(true);
    }

    Ok(false)
}

/// Restores merge-touched paths (and any reconciled derived `.tracker/` index paths) to
/// `local_tree` after a post-checkout failure during a 3-way merge pull, preserving unrelated
/// unstaged local edits and pre-existing untracked files while removing files and newly emptied
/// parent directories introduced by `merged_tree`.
fn rollback_merge_checkout(
    repo: &Repository,
    local_tree: &Tree<'_>,
    merged_tree: &Tree<'_>,
    prefix: &str,
    resolved_derived_index_conflict: bool,
) -> Result<()> {
    let workdir = repo_workdir(repo)?;
    let merge_changed = changed_files_between(repo, Some(local_tree), merged_tree)?;
    let mut added_paths = Vec::new();
    let mut restore_paths = Vec::new();
    for path in merge_changed {
        if local_tree.get_path(Path::new(&path)).is_ok() {
            restore_paths.push(path);
        } else {
            added_paths.push(path);
        }
    }

    if resolved_derived_index_conflict {
        let tracker_spec = join_repo_path(prefix, ".tracker");
        for path in changed_paths_under(repo, &tracker_spec)? {
            if strip_repo_prefix(prefix, &path).is_some_and(is_derived_tracker_index_path)
                && local_tree.get_path(Path::new(&path)).is_ok()
            {
                restore_paths.push(path);
            }
        }
    }

    restore_paths.sort();
    restore_paths.dedup();

    if !restore_paths.is_empty() {
        let mut checkout = CheckoutBuilder::default();
        checkout
            .force()
            .remove_untracked(false)
            .disable_pathspec_match(true);
        for rel_path in &restore_paths {
            checkout.path(rel_path)?;
        }
        repo.checkout_tree(local_tree.as_object(), Some(&mut checkout))?;
    }

    for rel_path in &added_paths {
        let abs = workdir.join(rel_path);
        match std::fs::symlink_metadata(&abs) {
            Ok(meta) => {
                if meta.is_dir() {
                    std::fs::remove_dir(&abs)?;
                } else {
                    std::fs::remove_file(&abs)?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }

        let mut parent = abs.parent();
        while let Some(dir) = parent {
            if dir == workdir || !dir.starts_with(&workdir) {
                break;
            }
            if std::fs::remove_dir(dir).is_err() {
                break;
            }
            parent = dir.parent();
        }
    }

    if !added_paths.is_empty() {
        let mut index = repo.index()?;
        index.read(true)?;
        let mut removed_any = false;
        for rel_path in &added_paths {
            let path = Path::new(rel_path);
            if index.get_path(path, 0).is_some() {
                index.remove_path(path)?;
                removed_any = true;
            }
        }
        if removed_any {
            index.write()?;
        }
    }

    Ok(())
}

fn append_documented_fix_to_markdown(
    existing_markdown: &str,
    commit_sha: &str,
    date: &str,
    scope_id: &str,
    summary: &str,
    body: Option<&str>,
    changed_files: &[String],
) -> String {
    let mut out = existing_markdown.to_string();
    if !out.contains("## Fix Log & Agent Notes") {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\n## Fix Log & Agent Notes\n");
    } else if !out.ends_with('\n') {
        out.push('\n');
    }

    let files_formatted = if changed_files.is_empty() {
        ".tracker".to_string()
    } else {
        changed_files.join(", ")
    };

    out.push_str(&format!(
        "- **Commit `{commit_sha}`** ({date}) [`{scope_id}`]: {summary}\n  - Changed files: `{files_formatted}`\n"
    ));

    if let Some(notes) = body.map(str::trim).filter(|b| !b.is_empty()) {
        for line in notes.lines() {
            out.push_str(&format!("  - Note: {}\n", line.trim()));
        }
    }

    out
}

/// Validated, ready-to-commit form of a [`DocumentedCommitInput`].
struct PreparedCommit {
    auto_append_to_desc: bool,
    /// Repo-relative prefix of the project root (`""` when it is the workdir).
    prefix: String,
    /// Normalized project-relative workspace paths (never `.tracker/`).
    workspace_paths: Vec<String>,
    item_id: Option<String>,
    loaded_item: Option<(crate::storage::ItemLocation, crate::models::ItemDetail)>,
    resolved_scope: Option<String>,
    effective_summary: String,
    commit_message: String,
}

impl TrackerStorage {
    /// Returns the current Git `HEAD` short SHA for the workspace or `"uncommitted"` if unavailable.
    pub fn git_head_short_sha(&self) -> String {
        head_short_sha_or_uncommitted(self.project_root())
    }

    /// Returns the Git status for the repository containing `.tracker/`, including
    /// `dirty_workspace_files`, `dirty_tracker_files`, `ahead_count`, `behind_count`, and `remote_url`.
    pub fn git_status(&self) -> Result<GitRepoStatus> {
        let root = self.project_root();
        if let Ok(project) = self.read_project() {
            repo_status_with_hints(&root, Some(&project.git.remote), Some(&project.git.branch))
        } else {
            repo_status(&root)
        }
    }

    /// Stages all `.tracker/` changes and creates a commit with `message`.
    pub fn git_commit_tracker(&self, message: Option<&str>) -> Result<Option<String>> {
        stage_and_commit_tracker(self.project_root(), message)
    }

    /// Returns the vault credential accounts bound to this project in the machine-local
    /// registry at `<config_dir>/projects.toml` (empty when unbound).
    pub fn credential_accounts_in(&self, config_dir: &Path) -> Result<Vec<String>> {
        credential_accounts_for_root_in(config_dir, &self.project_root())
    }

    /// Binds vault credential `account` to this project in the machine-local registry
    /// (`<nebulous_config_dir>/projects.toml`). Git-synced `project.toml` is never consulted.
    pub fn bind_credential_account(&self, account: &str) -> Result<()> {
        self.bind_credential_account_in(&nebulous_config_dir(), account)
    }

    /// Binds vault credential `account` to this project in the registry under `config_dir`.
    pub fn bind_credential_account_in(&self, config_dir: &Path, account: &str) -> Result<()> {
        crate::models::registry::bind_credential_account_in(
            config_dir,
            &self.project_root(),
            account,
        )
        .map(|_| ())
    }

    /// Returns this project's default locally bound credential account, or an error when none
    /// is bound (credentials are never keyed from git-synced `project.toml`).
    pub fn require_credential_account(&self) -> Result<String> {
        self.credential_accounts_in(&nebulous_config_dir())?
            .into_iter()
            .next()
            .ok_or_else(|| {
                TrackerError::ValidationError(format!(
                    "No credential account is bound to project root '{}' in the local registry; bind one with TrackerStorage::bind_credential_account",
                    self.project_root().display()
                ))
            })
    }

    /// Selects the vault account to use: an explicit `requested` account must be bound to this
    /// project in the local registry; otherwise the first bound account (if any) is used.
    fn select_credential_account(
        &self,
        config_dir: &Path,
        requested: Option<&str>,
    ) -> Result<Option<String>> {
        let bound = self.credential_accounts_in(config_dir)?;
        let Some(raw) = requested.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(bound.into_iter().next());
        };
        let account = validate_credential_account_name(raw).map_err(|e| {
            TrackerError::ValidationError(format!(
                "auth_override must be a vault account name bound to this project in the local registry: {e}"
            ))
        })?;
        if !bound.contains(&account) {
            return Err(TrackerError::ValidationError(format!(
                "auth_override account '{account}' is not bound to this project in the local registry"
            )));
        }
        Ok(Some(account))
    }

    /// Resolves authentication material (HTTPS PAT and SSH credentials from `SecureStorage` /
    /// `KeyPairManager`, `~/.ssh/id_ed25519`, or `SSH_AUTH_SOCK`) for this project.
    pub fn resolve_git_auth(&self, request: &GitAuthRequest) -> Result<GitAuthMaterial> {
        let default_manager = self.keypair_manager().ok();
        self.resolve_git_auth_with_manager(default_manager.as_ref(), request)
    }

    /// Resolves authentication material using an explicit [`KeyPairManager`] (when provided)
    /// alongside keyring/fallback PAT storage, `~/.ssh/id_ed25519`, and `SSH_AUTH_SOCK`.
    ///
    /// Vault credentials are looked up only under accounts bound to this project in the
    /// machine-local registry next to the manager's vault (or [`nebulous_config_dir`]).
    pub fn resolve_git_auth_with_manager(
        &self,
        manager: Option<&KeyPairManager>,
        request: &GitAuthRequest,
    ) -> Result<GitAuthMaterial> {
        let config_dir = manager
            .map(|m| m.storage().config_dir().to_path_buf())
            .unwrap_or_else(nebulous_config_dir);
        let account = self.select_credential_account(&config_dir, request.account.as_deref())?;

        let mut pat = request
            .pat
            .as_ref()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .map(|t| Zeroizing::new(t.to_string()));
        let mut ssh_keypair = None;

        if let Some(ref account) = account {
            if pat.is_none() {
                pat = match manager {
                    Some(mgr) => mgr.get_pat(account).ok(),
                    None => get_pat_from_keyring(account).ok().map(Zeroizing::new),
                };
            }
            if let Some(mgr) = manager {
                ssh_keypair = mgr.get_ssh_keypair(account).ok();
            }
        }

        let ssh_auth_sock = std::env::var("SSH_AUTH_SOCK")
            .ok()
            .filter(|s| !s.trim().is_empty());

        Ok(GitAuthMaterial {
            pat,
            ssh_keypair,
            ssh_key_file: discover_local_ssh_key_files(),
            ssh_auth_sock,
        })
    }

    /// Stores a Personal Access Token (PAT) in the OS keyring and encrypted vault under this
    /// project's locally bound credential account.
    pub fn store_pat(&self, token: &str) -> Result<()> {
        store_pat_in_keyring(&self.require_credential_account()?, token)
    }

    /// Retrieves the Personal Access Token (PAT) for this project's locally bound credential account.
    pub fn get_pat(&self) -> Result<String> {
        get_pat_from_keyring(&self.require_credential_account()?)
    }

    /// Deletes the Personal Access Token (PAT) for this project's locally bound credential account.
    pub fn delete_pat(&self) -> Result<()> {
        delete_pat_from_keyring(&self.require_credential_account()?)
    }

    /// Fetches the configured remote and branch without modifying the working tree, returning
    /// the updated [`GitRepoStatus`] with `ahead_count` and `behind_count`.
    pub fn git_fetch(&self, auth: &GitAuthRequest) -> Result<GitRepoStatus> {
        let project = self.read_project()?;
        let auth = self.resolve_git_auth(auth)?;
        fetch_repo_with_auth(
            self.project_root(),
            &project.git.remote,
            &project.git.branch,
            auth,
        )
    }

    /// Pushes the configured branch to the configured remote in `project.toml` `[git]`.
    ///
    /// Uses the bound `auth.account` / `auth.pat` if provided, otherwise resolves HTTPS PAT or SSH credentials from
    /// [`SecureStorage`] / [`KeyPairManager`], `~/.ssh/id_ed25519`, or `SSH_AUTH_SOCK`.
    pub fn git_push(&self, auth: &GitAuthRequest) -> Result<()> {
        let project = self.read_project()?;
        let auth = self.resolve_git_auth(auth)?;
        push_repo_with_auth(
            self.project_root(),
            &project.git.remote,
            &project.git.branch,
            auth,
        )
    }

    /// Pulls the configured branch from the configured remote in `project.toml` `[git]` and
    /// reconciles `.tracker/` indexes if new commits were pulled.
    pub fn git_pull(&self, auth: &GitAuthRequest) -> Result<bool> {
        Ok(self.git_pull_with_report(auth)?.updated)
    }

    /// Same as [`Self::git_pull`], but keeps the post-pull reconcile's duplicate item IDs.
    pub fn git_pull_with_report(&self, auth: &GitAuthRequest) -> Result<GitPullOutcome> {
        let project = self.read_project()?;
        let auth = self.resolve_git_auth(auth)?;
        let updated = pull_repo_with_auth(
            self.project_root(),
            &project.git.remote,
            &project.git.branch,
            auth,
        )?;
        let duplicate_ids = if updated {
            self.reconcile_indexes()?.duplicate_ids
        } else {
            Vec::new()
        };
        Ok(GitPullOutcome {
            updated,
            duplicate_ids,
        })
    }

    /// Validates `input` against path rules and `[git.commit_policy]` without staging or
    /// committing anything. [`Self::git_commit_documented`] runs the same checks; callers that
    /// mutate tracker state before committing (e.g. `neb done -c`) call this first.
    pub fn validate_documented_commit(&self, input: &DocumentedCommitInput) -> Result<()> {
        self.prepare_documented_commit(input).map(|_| ())
    }

    fn prepare_documented_commit(&self, input: &DocumentedCommitInput) -> Result<PreparedCommit> {
        let project = self.read_project()?;
        let policy = &project.git.commit_policy;
        let root = self.project_root();
        let repo = Repository::discover(&root)?;
        let workdir = repo_workdir(&repo)?;
        let canonical_workdir = workdir.canonicalize()?;
        let prefix = project_prefix(&repo, &root)?;
        let head_tree = repo
            .head()
            .ok()
            .and_then(|h| h.peel_to_commit().ok())
            .and_then(|c| c.tree().ok());

        let mut workspace_paths: Vec<String> = Vec::with_capacity(input.paths.len());
        for raw_p in &input.paths {
            let trimmed = raw_p.trim();
            if trimmed.starts_with('/')
                || trimmed.starts_with('\\')
                || Path::new(trimmed).is_absolute()
                || trimmed.chars().nth(1) == Some(':')
            {
                return Err(TrackerError::ValidationError(format!(
                    "Unsafe path '{raw_p}' (absolute paths are not allowed; use project-relative paths)"
                )));
            }
            if contains_glob_metachar(trimmed) {
                return Err(TrackerError::ValidationError(format!(
                    "Unsafe path '{raw_p}' (glob metacharacters * ? [ ] {{ }} are not allowed; list explicit paths)"
                )));
            }
            let norm = normalize_relative_path_str(trimmed);
            if norm.is_empty() || norm == "." {
                return Err(TrackerError::ValidationError(format!(
                    "Unsafe path '{raw_p}' (the whole project root cannot be staged; list explicit paths)"
                )));
            }
            if norm.split('/').any(|seg| seg == "..") {
                return Err(TrackerError::ValidationError(format!(
                    "Unsafe relative path '{raw_p}' (parent traversal '..' is not allowed)"
                )));
            }
            if norm.split('/').any(|seg| seg == ".git") {
                return Err(TrackerError::ValidationError(format!(
                    "Unsafe path '{raw_p}' (.git internals cannot be staged)"
                )));
            }
            if is_tracker_relative_path(&norm) {
                // `.tracker/` is always staged; listing it is a no-op.
                continue;
            }

            let on_disk = root.join(&norm);
            let exists_on_disk = std::fs::symlink_metadata(&on_disk).is_ok();
            if exists_on_disk {
                let resolved_parent = on_disk
                    .parent()
                    .map(Path::canonicalize)
                    .transpose()?
                    .unwrap_or_else(|| canonical_workdir.clone());
                if !resolved_parent.starts_with(&canonical_workdir) {
                    return Err(TrackerError::ValidationError(format!(
                        "Unsafe path '{raw_p}' resolves outside the repository workdir"
                    )));
                }
            }
            let repo_rel = join_repo_path(&prefix, &norm);
            let exists_in_head = head_tree
                .as_ref()
                .is_some_and(|t| t.get_path(Path::new(&repo_rel)).is_ok());
            if !exists_on_disk && !exists_in_head {
                return Err(TrackerError::ValidationError(format!(
                    "Path '{norm}' does not exist in workspace or HEAD"
                )));
            }
            if !workspace_paths.contains(&norm) {
                workspace_paths.push(norm);
            }
        }

        if input.tracker_only && !workspace_paths.is_empty() {
            return Err(TrackerError::ValidationError(
                "Workspace paths were provided but tracker_only is true; set tracker_only=false to commit workspace files".to_string(),
            ));
        }
        if !input.tracker_only && workspace_paths.is_empty() {
            return Err(TrackerError::ValidationError(
                "Workspace commits require explicit `paths` (files or directories relative to the project root); use tracker_only=true to commit only .tracker/".to_string(),
            ));
        }

        let normalized_item_id = input
            .item_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let normalized_scope_override = input
            .scope_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let trimmed_summary = input.summary.trim().to_string();

        let is_pure_tracker_commit = normalized_item_id.is_none() && input.tracker_only;

        let loaded_item = if let Some(ref item_id) = normalized_item_id {
            Some(self.load_item_detail_by_id(item_id)?)
        } else {
            None
        };

        let resolved_scope = normalized_scope_override
            .or_else(|| loaded_item.as_ref().map(|(loc, _)| loc.scope_id.clone()));

        if !is_pure_tracker_commit {
            if policy.require_item_id && normalized_item_id.is_none() {
                return Err(TrackerError::ValidationError(
                    "Commit policy requires an item_id (e.g. BUG-0001, FEAT-0001 or TASK-0001) when committing workspace code changes".to_string(),
                ));
            }

            if policy.require_scope && resolved_scope.is_none() {
                return Err(TrackerError::ValidationError(
                    "Commit policy requires a domain scope_id for code commits".to_string(),
                ));
            }

            if policy.require_summary && trimmed_summary.is_empty() {
                return Err(TrackerError::ValidationError(
                    "Commit policy requires a non-empty commit summary".to_string(),
                ));
            }

            if policy.min_summary_length > 0
                && (policy.require_summary || !trimmed_summary.is_empty())
                && trimmed_summary.chars().count() < policy.min_summary_length
            {
                return Err(TrackerError::ValidationError(format!(
                    "Commit summary must be at least {} characters (got {})",
                    policy.min_summary_length,
                    trimmed_summary.chars().count()
                )));
            }
        }

        let effective_summary = if trimmed_summary.is_empty() {
            "sync .tracker metadata state".to_string()
        } else {
            trimmed_summary
        };

        let header = match (&normalized_item_id, &resolved_scope) {
            (Some(item_id), Some(scope_id)) => {
                format!("[{item_id}]({scope_id}) {effective_summary}")
            }
            (Some(item_id), None) => format!("[{item_id}] {effective_summary}"),
            (None, _) if is_pure_tracker_commit => {
                let scope_tag = resolved_scope.as_deref().unwrap_or("sync");
                format!("[TRACKER]({scope_tag}) {effective_summary}")
            }
            (None, Some(scope_id)) => format!("[WORKSPACE]({scope_id}) {effective_summary}"),
            (None, None) => format!("[WORKSPACE] {effective_summary}"),
        };

        let commit_message = match input
            .body
            .as_deref()
            .map(str::trim)
            .filter(|b| !b.is_empty())
        {
            Some(body) => format!("{header}\n\n{body}"),
            None => header,
        };

        Ok(PreparedCommit {
            auto_append_to_desc: policy.auto_append_to_desc,
            prefix,
            workspace_paths,
            item_id: normalized_item_id,
            loaded_item,
            resolved_scope,
            effective_summary,
            commit_message,
        })
    }

    /// Stages `.tracker/` only (the default) OR `.tracker/` + explicitly listed workspace paths,
    /// validates `[git.commit_policy]`, formats a structured commit message, and (when an `item_id`
    /// is linked and `auto_append_to_desc` is enabled) automatically records the commit SHA, date,
    /// changed file list, and summary in `item.toml` (`history.previous_fixes`) and `desc.md`
    /// (`## Fix Log & Agent Notes`), re-staging `.tracker/` so the documentation and code commit
    /// remain atomic.
    ///
    /// The commit is built from a private in-memory index seeded from `HEAD`; the user's staging
    /// area is never used as a source, and afterwards only the committed paths are refreshed in it.
    pub fn git_commit_documented(
        &self,
        input: DocumentedCommitInput,
    ) -> Result<DocumentedCommitOutcome> {
        self.git_commit_documented_reporting_head(input)
            .map_err(|e| e.error)
    }

    pub(crate) fn git_commit_documented_reporting_head(
        &self,
        input: DocumentedCommitInput,
    ) -> std::result::Result<DocumentedCommitOutcome, DocumentedCommitError> {
        self.git_commit_documented_reporting_head_with_pre_advance_hook(input, |_| {})
    }

    #[cfg(test)]
    fn git_commit_documented_with_pre_advance_hook(
        &self,
        input: DocumentedCommitInput,
        before_advance: impl FnOnce(&Repository),
    ) -> Result<DocumentedCommitOutcome> {
        self.git_commit_documented_reporting_head_with_pre_advance_hook(input, before_advance)
            .map_err(|e| e.error)
    }

    fn git_commit_documented_reporting_head_with_pre_advance_hook(
        &self,
        input: DocumentedCommitInput,
        before_advance: impl FnOnce(&Repository),
    ) -> std::result::Result<DocumentedCommitOutcome, DocumentedCommitError> {
        let no_advance = |error: TrackerError| DocumentedCommitError {
            error,
            advanced_head_sha: None,
        };
        let prepared = self.prepare_documented_commit(&input).map_err(no_advance)?;
        let root = self.project_root();
        let repo = Repository::discover(&root).map_err(|e| no_advance(e.into()))?;

        let (outcome, final_tree) = (|| -> Result<(DocumentedCommitOutcome, Option<Tree<'_>>)> {
            let workdir = repo_workdir(&repo)?;
            let prefix = prepared.prefix.as_str();
            let head_ref = repo.find_reference("HEAD")?;
            let initial_head_symbolic = head_ref.symbolic_target()?.map(str::to_string);
            let parent_commit = head_ref.peel_to_commit().ok();
            let parent_tree = parent_commit.as_ref().and_then(|p| p.tree().ok());

            let (_stage_repo, mut index) = open_private_staging(&workdir, parent_tree.as_ref())?;
            stage_tracker_dir(&mut index, prefix)?;
            for p in &prepared.workspace_paths {
                stage_explicit_path(&mut index, &workdir, &join_repo_path(prefix, p))?;
            }

            let tree_id = index.write_tree_to(&repo)?;
            let tree = repo.find_tree(tree_id)?;

            let no_changes = parent_commit
                .as_ref()
                .is_some_and(|parent| parent.tree_id() == tree_id);
            let changed_files = if no_changes {
                Vec::new()
            } else {
                changed_files_between(&repo, parent_tree.as_ref(), &tree)?
            };
            if no_changes || changed_files.is_empty() {
                if !input.allow_empty_ok {
                    return Err(TrackerError::ValidationError(
                        "No changes to commit in workspace or .tracker/".to_string(),
                    ));
                }
                let head_sha = parent_commit
                    .as_ref()
                    .map(|parent| short_sha_for_oid(&repo, parent.id()))
                    .unwrap_or_default();
                return Ok((
                    DocumentedCommitOutcome {
                        commit_sha: head_sha.clone(),
                        recorded_fix_sha: head_sha,
                        message: prepared.commit_message,
                        item_id: prepared.item_id,
                        scope_id: prepared.resolved_scope,
                        changed_files: Vec::new(),
                        documentation_updated: false,
                        nothing_to_commit: true,
                    },
                    None,
                ));
            }

            let sig = resolve_signature(&repo)?;
            let commit_message = prepared.commit_message;
            let effective_summary = prepared.effective_summary;
            let resolved_scope = prepared.resolved_scope;
            let parents: Vec<&git2::Commit<'_>> = parent_commit.iter().collect();

            let (
                final_commit_sha,
                recorded_fix_sha,
                final_tree,
                changed_files,
                documentation_updated,
            ) = if let Some((loc, mut detail)) = prepared
                .loaded_item
                .filter(|_| prepared.auto_append_to_desc)
            {
                let initial_commit_oid =
                    repo.commit(None, &sig, &sig, &commit_message, &tree, &parents)?;
                let recorded_fix_sha = short_sha_for_oid(&repo, initial_commit_oid);
                let snapshot = detail.clone();

                let today = today_date_string();
                let workspace_or_changed: Vec<String> = changed_files
                    .iter()
                    .filter(|p| !is_tracker_relative_path(p))
                    .cloned()
                    .collect();
                let files_for_log = if workspace_or_changed.is_empty() {
                    changed_files.clone()
                } else {
                    workspace_or_changed
                };

                let fix_summary_with_files =
                    format!("{effective_summary} [files: {}]", files_for_log.join(", "));
                detail.manifest.history.previous_fixes.push(PreviousFix {
                    date: today.clone(),
                    commit: recorded_fix_sha.clone(),
                    summary: fix_summary_with_files,
                });
                detail.manifest.item.updated_at = now_rfc3339();

                let scope_label = resolved_scope.as_deref().unwrap_or(&loc.scope_id);
                detail.description_markdown = append_documented_fix_to_markdown(
                    &detail.description_markdown,
                    &recorded_fix_sha,
                    &today,
                    scope_label,
                    &effective_summary,
                    input.body.as_deref(),
                    &files_for_log,
                );

                let doc_result: Result<(String, Tree<'_>, Vec<String>)> = (|| {
                    self.write_item_detail(&loc.phase_id, &loc.scope_id, &detail)?;
                    self.sync_parent_indexes_for_item(
                        &loc.phase_id,
                        &loc.scope_id,
                        &detail.manifest,
                    )?;
                    stage_tracker_dir(&mut index, prefix)?;
                    let doc_tree_id = index.write_tree_to(&repo)?;
                    let doc_tree = repo.find_tree(doc_tree_id)?;
                    let doc_changed =
                        changed_files_between(&repo, parent_tree.as_ref(), &doc_tree)?;
                    let initial_commit = repo.find_commit(initial_commit_oid)?;
                    let item_id = prepared
                        .item_id
                        .as_deref()
                        .unwrap_or(snapshot.manifest.item.id.as_str());
                    let doc_message =
                        format!("[{item_id}]({scope_label}) docs: record fix {recorded_fix_sha}");
                    let doc_commit_oid = repo.commit(
                        None,
                        &sig,
                        &sig,
                        &doc_message,
                        &doc_tree,
                        &[&initial_commit],
                    )?;
                    before_advance(&repo);
                    advance_head_cas(
                        &repo,
                        initial_head_symbolic.as_deref(),
                        parent_commit.as_ref().map(git2::Commit::id),
                        doc_commit_oid,
                        &doc_message,
                    )?;
                    let final_sha = short_sha_for_oid(&repo, doc_commit_oid);
                    Ok((final_sha, doc_tree, doc_changed))
                })();

                let (doc_sha, doc_tree, doc_changed) = match doc_result {
                    Ok(res) => res,
                    Err(err) => {
                        return Err(self.rollback_documented_fix(&loc, &snapshot, err));
                    }
                };

                (doc_sha, recorded_fix_sha, doc_tree, doc_changed, true)
            } else {
                let commit_oid = repo.commit(None, &sig, &sig, &commit_message, &tree, &parents)?;
                before_advance(&repo);
                advance_head_cas(
                    &repo,
                    initial_head_symbolic.as_deref(),
                    parent_commit.as_ref().map(git2::Commit::id),
                    commit_oid,
                    &commit_message,
                )?;
                let sha = short_sha_for_oid(&repo, commit_oid);
                (sha.clone(), sha, tree, changed_files, false)
            };

            Ok((
                DocumentedCommitOutcome {
                    commit_sha: final_commit_sha,
                    recorded_fix_sha,
                    message: commit_message,
                    item_id: prepared.item_id,
                    scope_id: resolved_scope,
                    changed_files,
                    documentation_updated,
                    nothing_to_commit: false,
                },
                Some(final_tree),
            ))
        })()
        .map_err(no_advance)?;

        if let Some(final_tree) = final_tree {
            // `git commit --only` semantics: refresh just the committed paths in the user's index.
            if let Err(error) = sync_user_index_paths(&repo, &final_tree, &outcome.changed_files) {
                return Err(DocumentedCommitError {
                    error,
                    advanced_head_sha: Some(outcome.commit_sha),
                });
            }
        }

        Ok(outcome)
    }

    fn rollback_documented_fix(
        &self,
        loc: &crate::storage::ItemLocation,
        snapshot: &crate::models::ItemDetail,
        commit_err: TrackerError,
    ) -> TrackerError {
        let mut rollback_errors = Vec::new();

        if let Err(err) = self.write_item_detail(&loc.phase_id, &loc.scope_id, snapshot) {
            rollback_errors.push(format!("restore item detail: {err}"));
        }
        if let Err(err) =
            self.sync_parent_indexes_for_item(&loc.phase_id, &loc.scope_id, &snapshot.manifest)
        {
            rollback_errors.push(format!("sync parent indexes: {err}"));
        }

        if rollback_errors.is_empty() {
            commit_err
        } else {
            TrackerError::GitError(format!(
                "{commit_err}; rollback also failed: {}",
                rollback_errors.join("; ")
            ))
        }
    }

    /// Stages and commits any dirty `.tracker/` changes, then pulls and pushes if the configured
    /// remote exists in the repository.
    pub fn git_sync(&self, message: Option<&str>, auth: &GitAuthRequest) -> Result<Option<String>> {
        Ok(self.git_sync_with_report(message, auth)?.sha)
    }

    /// Same as [`Self::git_sync`], but keeps the post-pull reconcile's duplicate item IDs.
    pub fn git_sync_with_report(
        &self,
        message: Option<&str>,
        auth: &GitAuthRequest,
    ) -> Result<GitSyncOutcome> {
        let committed_sha = self.git_commit_tracker(message)?;
        let project = self.read_project()?;
        let repo = Repository::discover(self.project_root())?;
        let duplicate_ids = if repo.find_remote(&project.git.remote).is_ok() {
            let pull_outcome = self.git_pull_with_report(auth)?;
            if !pull_outcome.duplicate_ids.is_empty() {
                return Err(TrackerError::GitError(format!(
                    "Sync aborted before push: duplicate item IDs detected after pull: {}",
                    pull_outcome.duplicate_ids.join(", ")
                )));
            }
            self.git_push(auth)?;
            pull_outcome.duplicate_ids
        } else {
            Vec::new()
        };
        Ok(GitSyncOutcome {
            sha: committed_sha.or_else(|| head_short_sha_from_repo(&repo).ok()),
            duplicate_ids,
        })
    }
}

fn advance_head_cas(
    repo: &Repository,
    initial_head_symbolic: Option<&str>,
    expected_parent_oid: Option<Oid>,
    new_oid: Oid,
    log_message: &str,
) -> Result<()> {
    let head_ref = repo.find_reference("HEAD")?;
    let current_head_symbolic = head_ref.symbolic_target()?.map(str::to_string);
    if current_head_symbolic.as_deref() != initial_head_symbolic {
        return Err(TrackerError::GitError(format!(
            "HEAD changed concurrently before ref update (expected {:?}, found {:?})",
            initial_head_symbolic,
            current_head_symbolic.as_deref()
        )));
    }

    match expected_parent_oid {
        Some(parent_oid) => {
            let target_ref = initial_head_symbolic.unwrap_or("HEAD");
            repo.reference_matching(target_ref, new_oid, true, parent_oid, log_message)
                .map_err(|err| {
                    TrackerError::GitError(format!(
                        "Failed to advance {target_ref} from {parent_oid} to {new_oid} (concurrent update?): {err}"
                    ))
                })?;
        }
        None => {
            let symbolic = initial_head_symbolic.ok_or_else(|| {
                TrackerError::GitError(
                    "Cannot create initial commit on detached unborn HEAD".to_string(),
                )
            })?;
            repo.reference(symbolic, new_oid, false, log_message)
                .map_err(|err| {
                    TrackerError::GitError(format!(
                        "Failed to create unborn branch {symbolic} at {new_oid} (concurrent update?): {err}"
                    ))
                })?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_pat_in_keyring_rejects_empty_and_whitespace_tokens() {
        for bad_token in ["", "   ", "\t\n"] {
            let err = store_pat_in_keyring("testuser/repo", bad_token)
                .expect_err("empty/whitespace PAT must be rejected");
            assert!(
                matches!(err, TrackerError::ValidationError(_)),
                "expected ValidationError, got {err:?}"
            );
            let msg = err.to_string();
            assert!(msg.contains("must not be empty"), "{msg}");
            assert!(!msg.contains("testuser/repo"), "{msg}");
        }
    }

    #[test]
    fn store_pat_in_keyring_rejects_empty_account_without_echoing_secret() {
        let secret = "ghp_secret_never_echo_me";
        let err = store_pat_in_keyring("   ", secret).expect_err("empty account must be rejected");
        assert!(
            matches!(err, TrackerError::ValidationError(_)),
            "expected ValidationError, got {err:?}"
        );
        let msg = err.to_string();
        assert!(
            !msg.contains(secret),
            "error message must not echo secret: {msg}"
        );
    }

    #[test]
    fn push_remote_url_prefers_pushurl_over_fetch_url() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let repo = Repository::init(dir.path()).expect("init repo");
        repo.remote("origin", "https://fetch.example.com/org/repo.git")
            .expect("add origin");
        repo.remote_set_pushurl("origin", Some("https://push.example.com:8443/org/repo.git"))
            .expect("set origin pushurl");
        repo.remote("upstream", "https://fetch.example.com/org/repo.git")
            .expect("add upstream");

        let origin = repo.find_remote("origin").expect("find origin");
        assert_eq!(
            effective_push_remote_url(&origin).as_deref(),
            Some("https://push.example.com:8443/org/repo.git")
        );

        let upstream = repo.find_remote("upstream").expect("find upstream");
        assert_eq!(
            effective_push_remote_url(&upstream).as_deref(),
            Some("https://fetch.example.com/org/repo.git")
        );
    }

    #[test]
    fn is_temp_atomic_path_only_matches_atomic_temp_suffix() {
        assert!(is_temp_atomic_path(".item.toml.tmp.1234.5"));
        assert!(is_temp_atomic_path(".tracker/.project.toml.tmp.99.1"));
        assert!(!is_temp_atomic_path("src/notes.tmp.txt"));
        assert!(!is_temp_atomic_path("src/foo.tmp.rs"));
        assert!(!is_temp_atomic_path(".tmp.abc.def"));
        assert_eq!(
            temp_atomic_filter(Path::new(".tracker/.project.toml.tmp.99.1"), &[]),
            1
        );
        assert_eq!(temp_atomic_filter(Path::new("src/notes.tmp.txt"), &[]), 0);
    }

    fn commit_blob(
        repo: &Repository,
        update_ref: Option<&str>,
        content: &str,
        message: &str,
        parents: &[Oid],
    ) -> Oid {
        let blob_oid = repo.blob(content.as_bytes()).expect("create blob");
        let mut builder = repo.treebuilder(None).expect("create treebuilder");
        builder
            .insert("file.txt", blob_oid, 0o100644)
            .expect("insert blob");
        let tree_oid = builder.write().expect("write tree");
        let tree = repo.find_tree(tree_oid).expect("find tree");
        let sig = Signature::now("Test User", "testuser@example.com").expect("signature");
        let parent_commits: Vec<git2::Commit<'_>> = parents
            .iter()
            .map(|oid| repo.find_commit(*oid).expect("find parent"))
            .collect();
        let parent_refs: Vec<&git2::Commit<'_>> = parent_commits.iter().collect();
        repo.commit(update_ref, &sig, &sig, message, &tree, &parent_refs)
            .expect("commit")
    }

    #[test]
    fn advance_head_cas_rejects_concurrent_head_move_and_branch_switch() {
        // (a) Concurrent commit on the same branch -> Err, concurrent commit stays at HEAD.
        let dir = tempfile::TempDir::new().expect("tempdir");
        let repo = Repository::init(dir.path()).expect("init repo");
        let c1 = commit_blob(&repo, Some("HEAD"), "v1\n", "initial", &[]);
        let initial_sym = repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("symbolic HEAD");

        let c_concurrent = commit_blob(&repo, Some("HEAD"), "concurrent\n", "concurrent", &[c1]);
        let c_ours = commit_blob(&repo, None, "ours\n", "ours", &[c1]);
        let err = advance_head_cas(&repo, Some(&initial_sym), Some(c1), c_ours, "cas move")
            .expect_err("concurrent HEAD move must fail CAS");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert_eq!(
            repo.head()
                .expect("HEAD")
                .peel_to_commit()
                .expect("head commit")
                .id(),
            c_concurrent,
            "concurrent commit must remain intact at HEAD"
        );

        // (b) HEAD switched to another branch -> Err, both branches untouched.
        let concurrent_commit = repo
            .find_commit(c_concurrent)
            .expect("find concurrent commit");
        repo.branch("other", &concurrent_commit, false)
            .expect("create other branch");
        repo.set_head("refs/heads/other")
            .expect("switch HEAD to other");
        let c_after_switch = commit_blob(&repo, None, "after switch\n", "after", &[c_concurrent]);
        let err = advance_head_cas(
            &repo,
            Some(&initial_sym),
            Some(c_concurrent),
            c_after_switch,
            "cas branch switch",
        )
        .expect_err("branch switch must fail CAS");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("orig branch")
                .target(),
            Some(c_concurrent),
            "original branch must remain untouched"
        );
        assert_eq!(
            repo.find_reference("refs/heads/other")
                .expect("other branch")
                .target(),
            Some(c_concurrent),
            "other branch must remain untouched"
        );

        // (c) Unborn branch already created concurrently -> Err, existing branch commit preserved.
        let unborn_race_dir = tempfile::TempDir::new().expect("tempdir");
        let unborn_race_repo = Repository::init(unborn_race_dir.path()).expect("init repo");
        let unborn_sym = unborn_race_repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("unborn symbolic HEAD");
        let c_existing = commit_blob(&unborn_race_repo, Some("HEAD"), "existing\n", "first", &[]);
        let c_race = commit_blob(&unborn_race_repo, None, "race\n", "race", &[]);
        let err = advance_head_cas(
            &unborn_race_repo,
            Some(&unborn_sym),
            None,
            c_race,
            "cas unborn race",
        )
        .expect_err("concurrently created unborn branch must fail CAS");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert_eq!(
            unborn_race_repo
                .head()
                .expect("HEAD")
                .peel_to_commit()
                .expect("head commit")
                .id(),
            c_existing,
            "existing branch commit must be preserved"
        );

        // (d) Matching unborn branch, symbolic branch, and detached HEAD all succeed.
        let ok_dir = tempfile::TempDir::new().expect("tempdir");
        let ok_repo = Repository::init(ok_dir.path()).expect("init repo");
        let ok_sym = ok_repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("symbolic HEAD");

        let u1 = commit_blob(&ok_repo, None, "u1\n", "unborn initial", &[]);
        advance_head_cas(&ok_repo, Some(&ok_sym), None, u1, "advance unborn")
            .expect("matching unborn branch should succeed");
        assert_eq!(
            ok_repo
                .head()
                .expect("HEAD")
                .peel_to_commit()
                .expect("commit")
                .id(),
            u1
        );

        let u2 = commit_blob(&ok_repo, None, "u2\n", "symbolic next", &[u1]);
        advance_head_cas(&ok_repo, Some(&ok_sym), Some(u1), u2, "advance symbolic")
            .expect("matching symbolic branch should succeed");
        assert_eq!(
            ok_repo
                .head()
                .expect("HEAD")
                .peel_to_commit()
                .expect("commit")
                .id(),
            u2
        );

        ok_repo.set_head_detached(u2).expect("detach HEAD");
        let u3 = commit_blob(&ok_repo, None, "u3\n", "detached next", &[u2]);
        advance_head_cas(&ok_repo, None, Some(u2), u3, "advance detached")
            .expect("matching detached HEAD should succeed");
        assert_eq!(
            ok_repo
                .head()
                .expect("HEAD")
                .peel_to_commit()
                .expect("commit")
                .id(),
            u3
        );
        assert!(
            ok_repo
                .find_reference("HEAD")
                .expect("HEAD")
                .symbolic_target()
                .expect("symbolic target")
                .is_none(),
            "HEAD should remain detached"
        );
    }

    #[test]
    fn rollback_documented_fix_surfaces_rollback_errors() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let storage = TrackerStorage::init(dir.path(), "RollbackTest", "01_core", "Core")
            .expect("init tracker");
        storage
            .create_scope(
                Some("01_core"),
                "backend_core",
                "crates/backend_core",
                vec!["rust".to_string()],
                None,
            )
            .expect("create scope");
        let (loc, snapshot) = storage
            .create_bug(
                "Simulated rollback failure",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug");

        let tracker_dir = dir.path().join(".tracker");
        std::fs::remove_dir_all(&tracker_dir).expect("remove .tracker dir");
        std::fs::write(&tracker_dir, "blocked").expect("replace .tracker with regular file");

        let err = storage.rollback_documented_fix(
            &loc,
            &snapshot,
            TrackerError::GitError("simulated ref update failure".to_string()),
        );
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        let msg = err.to_string();
        assert!(
            msg.contains("simulated ref update failure"),
            "error must include original error: {msg}"
        );
        assert!(
            msg.contains("restore item detail"),
            "error must include item detail rollback error: {msg}"
        );
        assert!(
            msg.contains("sync parent indexes"),
            "error must include parent index sync rollback error: {msg}"
        );
    }

    fn setup_tracker_repo(
        auto_append_to_desc: bool,
    ) -> (tempfile::TempDir, Repository, TrackerStorage) {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let repo = Repository::init(dir.path()).expect("init repo");
        let mut cfg = repo.config().expect("repo config");
        cfg.set_str("user.name", "Test User").expect("user.name");
        cfg.set_str("user.email", "testuser@example.com")
            .expect("user.email");
        let storage =
            TrackerStorage::init(dir.path(), "CasTest", "01_core", "Core").expect("init tracker");
        storage
            .create_scope(
                Some("01_core"),
                "backend_core",
                "crates/backend_core",
                vec!["rust".to_string()],
                None,
            )
            .expect("create scope");
        let mut project = storage.read_project().expect("read project");
        project.git.commit_policy.auto_append_to_desc = auto_append_to_desc;
        storage.write_project(&project).expect("write project");
        (dir, repo, storage)
    }

    #[test]
    fn git_commit_documented_else_branch_rejects_concurrent_branch_switch() {
        let (_dir, repo, storage) = setup_tracker_repo(false);
        stage_and_commit_tracker(storage.project_root(), Some("initial tracker"))
            .expect("initial commit")
            .expect("commit sha");

        let initial_sym = repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("symbolic HEAD");
        let c1_commit = repo
            .head()
            .expect("HEAD")
            .peel_to_commit()
            .expect("C1 commit");
        let c1 = c1_commit.id();
        repo.branch("other", &c1_commit, false)
            .expect("create sibling branch other at C1");

        let (_loc, bug) = storage
            .create_bug(
                "Dirty tracker for else branch CAS test",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug");

        // Case 1: item_id = None, auto_append_to_desc = false
        let err = storage
            .git_commit_documented_with_pre_advance_hook(
                DocumentedCommitInput::tracker_only("else branch concurrent switch no item"),
                |r| {
                    r.set_head("refs/heads/other")
                        .expect("switch HEAD to other");
                },
            )
            .expect_err("concurrent branch switch must fail CAS");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert!(
            err.to_string().contains("HEAD changed concurrently"),
            "unexpected error message: {err}"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch")
                .target(),
            Some(c1),
            "initial branch must remain at C1"
        );
        assert_eq!(
            repo.find_reference("refs/heads/other")
                .expect("other branch")
                .target(),
            Some(c1),
            "other branch must remain at C1"
        );

        // Case 2: item_id = Some(...), auto_append_to_desc = false
        repo.set_head(&initial_sym)
            .expect("restore HEAD to initial branch");
        let err = storage
            .git_commit_documented_with_pre_advance_hook(
                DocumentedCommitInput::for_item(
                    &bug.manifest.item.id,
                    "else branch concurrent switch with item",
                ),
                |r| {
                    r.set_head("refs/heads/other")
                        .expect("switch HEAD to other");
                },
            )
            .expect_err(
                "concurrent branch switch must fail CAS with item_id and auto_append_to_desc=false",
            );
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert!(
            err.to_string().contains("HEAD changed concurrently"),
            "unexpected error message: {err}"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch")
                .target(),
            Some(c1),
            "initial branch must remain at C1"
        );
        assert_eq!(
            repo.find_reference("refs/heads/other")
                .expect("other branch")
                .target(),
            Some(c1),
            "other branch must remain at C1"
        );
    }

    #[test]
    fn stage_and_commit_tracker_rejects_concurrent_branch_switch() {
        let (_dir, repo, storage) = setup_tracker_repo(true);
        stage_and_commit_tracker(storage.project_root(), Some("initial tracker"))
            .expect("initial commit")
            .expect("commit sha");

        let initial_sym = repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("symbolic HEAD");
        let c1_commit = repo
            .head()
            .expect("HEAD")
            .peel_to_commit()
            .expect("C1 commit");
        let c1 = c1_commit.id();
        repo.branch("other", &c1_commit, false)
            .expect("create sibling branch other at C1");

        storage
            .create_bug(
                "Dirty tracker for stage_and_commit_tracker CAS test",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug");

        let err = stage_and_commit_tracker_with_pre_advance_hook(
            &storage.project_root(),
            Some("tracker commit racing branch switch"),
            |r| {
                r.set_head("refs/heads/other")
                    .expect("switch HEAD to other");
            },
        )
        .expect_err("concurrent branch switch must fail CAS");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert!(
            err.to_string().contains("HEAD changed concurrently"),
            "unexpected error message: {err}"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch")
                .target(),
            Some(c1),
            "initial branch must remain at C1"
        );
        assert_eq!(
            repo.find_reference("refs/heads/other")
                .expect("other branch")
                .target(),
            Some(c1),
            "other branch must remain at C1"
        );
    }

    #[test]
    fn stage_and_commit_tracker_and_else_branch_succeed_on_unborn_symbolic_and_detached_head() {
        let (_dir, repo, storage) = setup_tracker_repo(false);
        let initial_sym = repo
            .find_reference("HEAD")
            .expect("HEAD ref")
            .symbolic_target()
            .expect("symbolic target")
            .map(str::to_string)
            .expect("unborn symbolic HEAD");

        // 1. Unborn repo: stage_and_commit_tracker creates the initial commit cleanly.
        assert!(
            repo.head().is_err(),
            "repo should start on an unborn branch"
        );
        let sha1 = stage_and_commit_tracker(storage.project_root(), Some("unborn initial"))
            .expect("unborn commit")
            .expect("sha1");
        assert!(!sha1.is_empty());
        let c1 = repo
            .head()
            .expect("HEAD after unborn commit")
            .peel_to_commit()
            .expect("c1")
            .id();
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch ref")
                .target(),
            Some(c1)
        );

        // 2. Symbolic branch: stage_and_commit_tracker advances the symbolic branch cleanly.
        storage
            .create_bug(
                "Symbolic branch tracker commit",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug 1");
        let sha2 = stage_and_commit_tracker(storage.project_root(), Some("symbolic tracker"))
            .expect("symbolic commit")
            .expect("sha2");
        assert!(!sha2.is_empty());
        let c2 = repo
            .head()
            .expect("HEAD after symbolic commit")
            .peel_to_commit()
            .expect("c2")
            .id();
        assert_ne!(c2, c1);
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch ref")
                .target(),
            Some(c2)
        );

        // 3. Symbolic branch: git_commit_documented (auto_append_to_desc = false) advances cleanly.
        storage
            .create_bug(
                "Symbolic branch documented else commit",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug 2");
        let doc_sym = storage
            .git_commit_documented(DocumentedCommitInput::tracker_only(
                "symbolic documented else",
            ))
            .expect("symbolic documented else commit");
        assert!(!doc_sym.documentation_updated);
        let c3 = repo
            .head()
            .expect("HEAD after documented symbolic commit")
            .peel_to_commit()
            .expect("c3")
            .id();
        assert_ne!(c3, c2);
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch ref")
                .target(),
            Some(c3)
        );

        // 4. Detached HEAD: stage_and_commit_tracker advances detached HEAD cleanly.
        repo.set_head_detached(c3).expect("detach HEAD");
        storage
            .create_bug(
                "Detached HEAD tracker commit",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug 3");
        let sha4 = stage_and_commit_tracker(storage.project_root(), Some("detached tracker"))
            .expect("detached tracker commit")
            .expect("sha4");
        assert!(!sha4.is_empty());
        let c4 = repo
            .head()
            .expect("HEAD after detached tracker commit")
            .peel_to_commit()
            .expect("c4")
            .id();
        assert_ne!(c4, c3);
        assert!(
            repo.find_reference("HEAD")
                .expect("HEAD")
                .symbolic_target()
                .expect("symbolic target")
                .is_none(),
            "HEAD must remain detached"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch ref")
                .target(),
            Some(c3),
            "original branch must not move while HEAD is detached"
        );

        // 5. Detached HEAD: git_commit_documented (auto_append_to_desc = false) advances cleanly.
        storage
            .create_bug(
                "Detached HEAD documented else commit",
                Some("01_core"),
                Some("backend_core"),
                crate::models::Severity::Low,
                None,
            )
            .expect("create bug 4");
        let doc_det = storage
            .git_commit_documented(DocumentedCommitInput::tracker_only(
                "detached documented else",
            ))
            .expect("detached documented else commit");
        assert!(!doc_det.documentation_updated);
        let c5 = repo
            .head()
            .expect("HEAD after detached documented commit")
            .peel_to_commit()
            .expect("c5")
            .id();
        assert_ne!(c5, c4);
        assert!(
            repo.find_reference("HEAD")
                .expect("HEAD")
                .symbolic_target()
                .expect("symbolic target")
                .is_none(),
            "HEAD must remain detached"
        );
        assert_eq!(
            repo.find_reference(&initial_sym)
                .expect("initial branch ref")
                .target(),
            Some(c3),
            "original branch must still not move while HEAD is detached"
        );
    }

    #[test]
    fn git_commit_documented_reporting_head_distinguishes_pre_and_post_advance_failures() {
        for auto_append in [true, false] {
            let dir = tempfile::TempDir::new().expect("tempdir");
            let repo = Repository::init(dir.path()).expect("init git repo");
            {
                let mut cfg = repo.config().expect("git config");
                cfg.set_str("user.name", "Test User").expect("user.name");
                cfg.set_str("user.email", "testuser@example.com")
                    .expect("user.email");
            }

            let storage = TrackerStorage::init(dir.path(), "ReportHeadTest", "01_core", "Core")
                .expect("init tracker");
            storage
                .create_scope(
                    Some("01_core"),
                    "backend_core",
                    "src",
                    vec!["rust".to_string()],
                    None,
                )
                .expect("create scope");
            storage
                .create_bug(
                    "Target item for reporting head test",
                    Some("01_core"),
                    Some("backend_core"),
                    crate::models::Severity::Low,
                    None,
                )
                .expect("create BUG-0001");

            let mut project = storage.read_project().expect("read project");
            project.git.commit_policy.auto_append_to_desc = auto_append;
            storage.write_project(&project).expect("write project");

            stage_and_commit_tracker(storage.project_root(), Some("initial tracker commit"))
                .expect("initial commit");

            // Create a second bug so `.tracker/` has uncommitted changes to commit.
            storage
                .create_bug(
                    "Uncommitted change for reporting head test",
                    Some("01_core"),
                    Some("backend_core"),
                    crate::models::Severity::Low,
                    None,
                )
                .expect("create BUG-0002");

            let head_ref = repo.find_reference("HEAD").expect("find HEAD");
            let symbolic_ref = head_ref
                .symbolic_target()
                .expect("read symbolic HEAD")
                .expect("HEAD should be symbolic")
                .to_string();
            let head_before = head_ref.peel_to_commit().expect("peel HEAD before").id();

            // 1. Pre-advance failure: branch ref lock blocks `advance_head_cas`.
            let ref_lock_path = repo.path().join(format!("{symbolic_ref}.lock"));
            if let Some(parent) = ref_lock_path.parent() {
                std::fs::create_dir_all(parent).expect("create ref lock parent");
            }
            std::fs::write(&ref_lock_path, "locked\n").expect("create branch ref lock");

            let pre_err = storage
                .git_commit_documented_reporting_head(DocumentedCommitInput::for_item(
                    "BUG-0001",
                    "pre-advance ref lock failure",
                ))
                .expect_err("branch ref lock must fail before advancing HEAD");
            assert_eq!(
                pre_err.advanced_head_sha, None,
                "auto_append={auto_append}: pre-advance failure must report advanced_head_sha=None (err={:?})",
                pre_err.error
            );
            assert_eq!(
                repo.head()
                    .expect("HEAD after pre-advance failure")
                    .peel_to_commit()
                    .expect("peel HEAD")
                    .id(),
                head_before,
                "auto_append={auto_append}: HEAD must remain unchanged after pre-advance failure"
            );

            std::fs::remove_file(&ref_lock_path).expect("remove branch ref lock");

            // 2. Post-advance failure: `.git/index.lock` blocks `sync_user_index_paths` after `advance_head_cas`.
            let index_lock_path = repo.path().join("index.lock");
            std::fs::write(&index_lock_path, "locked\n").expect("create index.lock");

            let post_err = storage
                .git_commit_documented_reporting_head(DocumentedCommitInput::for_item(
                    "BUG-0001",
                    "post-advance index lock failure",
                ))
                .expect_err("index.lock must fail post-advance index sync");
            let head_after = repo
                .head()
                .expect("HEAD after post-advance failure")
                .peel_to_commit()
                .expect("peel HEAD after");
            assert_ne!(
                head_after.id(),
                head_before,
                "auto_append={auto_append}: HEAD must have advanced before index sync failed"
            );
            let expected_short_sha = short_sha_for_oid(&repo, head_after.id());
            assert_eq!(
                post_err.advanced_head_sha.as_deref(),
                Some(expected_short_sha.as_str()),
                "auto_append={auto_append}: post-advance failure must report new HEAD short SHA"
            );

            std::fs::remove_file(&index_lock_path).expect("remove index.lock");
        }
    }

    struct DivergedNormalMergeFixture {
        _remote_dir: tempfile::TempDir,
        local_dir: tempfile::TempDir,
        local_repo: Repository,
        c_local: Oid,
        c_remote: Oid,
    }

    fn setup_diverged_normal_merge_fixture(autocrlf: &str) -> DivergedNormalMergeFixture {
        let remote_dir = tempfile::TempDir::new().expect("remote tempdir");
        let remote_repo = Repository::init_bare(remote_dir.path()).expect("init bare remote");

        let local_dir = tempfile::TempDir::new().expect("local tempdir");
        let local_repo = Repository::init(local_dir.path()).expect("init local repo");
        {
            let mut cfg = local_repo.config().expect("local git config");
            cfg.set_str("user.name", "Test User")
                .expect("set user.name");
            cfg.set_str("user.email", "testuser@example.com")
                .expect("set user.email");
            // Explicitly set core.autocrlf so tests do not depend on host global git config
            // (Windows CI runners set core.autocrlf=true globally).
            cfg.set_str("core.autocrlf", autocrlf)
                .expect("set core.autocrlf");
        }
        local_repo
            .set_head("refs/heads/main")
            .expect("set initial HEAD to main");

        let sig = Signature::now("Test User", "testuser@example.com").expect("signature");

        // Create initial base commit on main and push to origin.
        std::fs::write(local_dir.path().join("base.txt"), "base\n").expect("write base.txt");
        let c_base = {
            let mut index = local_repo.index().expect("local index");
            index
                .add_path(Path::new("base.txt"))
                .expect("stage base.txt");
            index.write().expect("write index");
            let tree_id = index.write_tree().expect("write base tree");
            let tree = local_repo.find_tree(tree_id).expect("find base tree");
            local_repo
                .commit(Some("HEAD"), &sig, &sig, "initial base commit", &tree, &[])
                .expect("commit c_base")
        };

        let remote_url = remote_dir.path().to_str().expect("utf8 remote path");
        {
            let mut origin = local_repo
                .remote("origin", remote_url)
                .expect("add origin remote");
            origin
                .push(&["refs/heads/main:refs/heads/main"], None)
                .expect("push base commit to origin");
        }

        // Create diverged remote commit `c_remote` editing `remote.txt` on `origin/main`.
        let c_remote = {
            let remote_base = remote_repo
                .find_commit(c_base)
                .expect("find base on remote");
            let remote_base_tree = remote_base.tree().expect("remote base tree");
            let remote_blob = remote_repo
                .blob(b"remote content\n")
                .expect("create remote.txt blob");
            let mut tb = remote_repo
                .treebuilder(Some(&remote_base_tree))
                .expect("remote treebuilder");
            tb.insert("remote.txt", remote_blob, 0o100644)
                .expect("insert remote.txt");
            let remote_tree_id = tb.write().expect("write remote tree");
            let remote_tree = remote_repo
                .find_tree(remote_tree_id)
                .expect("find remote tree");
            remote_repo
                .commit(
                    Some("refs/heads/main"),
                    &sig,
                    &sig,
                    "remote commit",
                    &remote_tree,
                    &[&remote_base],
                )
                .expect("commit c_remote")
        };

        // Create diverged local commit `c_local` editing `local.txt` on `main`.
        std::fs::write(local_dir.path().join("local.txt"), "local content\n")
            .expect("write local.txt");
        let c_local = {
            let base_commit = local_repo.find_commit(c_base).expect("find local c_base");
            let mut index = local_repo.index().expect("local index");
            index
                .add_path(Path::new("local.txt"))
                .expect("stage local.txt");
            index.write().expect("write index");
            let tree_id = index.write_tree().expect("write local tree");
            let tree = local_repo.find_tree(tree_id).expect("find local tree");
            local_repo
                .commit(
                    Some("HEAD"),
                    &sig,
                    &sig,
                    "local commit",
                    &tree,
                    &[&base_commit],
                )
                .expect("commit c_local")
        };

        // Create sibling branch `other` pointing at `c_local`.
        {
            let c_local_commit = local_repo.find_commit(c_local).expect("find c_local");
            local_repo
                .branch("other", &c_local_commit, false)
                .expect("create sibling branch other");
        }

        DivergedNormalMergeFixture {
            _remote_dir: remote_dir,
            local_dir,
            local_repo,
            c_local,
            c_remote,
        }
    }

    #[test]
    fn pull_repo_with_auth_normal_merge_rejects_concurrent_branch_switch() {
        // Windows CI runners set core.autocrlf=true globally while this test compares
        // checked-out LF bytes.
        let fixture = setup_diverged_normal_merge_fixture("false");
        let local_dir = &fixture.local_dir;
        let local_repo = &fixture.local_repo;
        let c_local = fixture.c_local;
        let c_remote = fixture.c_remote;

        // Concurrent branch switch right before ref advance must fail closed and roll back.
        let err = pull_repo_with_auth_with_pre_advance_hook(
            local_dir.path(),
            "origin",
            "main",
            GitAuthMaterial::default(),
            |r| {
                r.set_head("refs/heads/other")
                    .expect("switch HEAD to other");
            },
        )
        .expect_err("concurrent branch switch during normal merge pull must fail");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert!(
            err.to_string().contains("HEAD changed concurrently"),
            "unexpected error message: {err}"
        );
        assert_eq!(
            local_repo
                .find_reference("refs/heads/main")
                .expect("main ref")
                .target(),
            Some(c_local),
            "refs/heads/main must not advance past c_local"
        );
        assert_eq!(
            local_repo
                .find_reference("refs/heads/other")
                .expect("other ref")
                .target(),
            Some(c_local),
            "refs/heads/other must not advance past c_local"
        );
        assert!(
            !local_dir.path().join("remote.txt").exists(),
            "remote.txt must be rolled back after failed ref advance"
        );
        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("local.txt")).expect("read local.txt"),
            "local content\n",
            "local.txt must retain its c_local content"
        );

        // Switching HEAD back to main and pulling cleanly must complete the 2-parent merge.
        local_repo
            .set_head("refs/heads/main")
            .expect("switch HEAD back to main");
        let pulled = pull_repo_with_auth(
            local_dir.path(),
            "origin",
            "main",
            GitAuthMaterial::default(),
        )
        .expect("pull after switching back to main must succeed");
        assert!(pulled, "expected pull_repo_with_auth to return Ok(true)");

        let merged_commit = local_repo
            .find_reference("refs/heads/main")
            .expect("main ref after pull")
            .peel_to_commit()
            .expect("peel merged commit");
        assert_eq!(
            merged_commit.parent_count(),
            2,
            "expected 2-parent merge commit"
        );
        assert_eq!(
            merged_commit.parent_id(0).expect("parent 0"),
            c_local,
            "first merge parent must be c_local"
        );
        assert_eq!(
            merged_commit.parent_id(1).expect("parent 1"),
            c_remote,
            "second merge parent must be c_remote"
        );
        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("local.txt"))
                .expect("read local.txt after merge"),
            "local content\n"
        );
        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("remote.txt"))
                .expect("read remote.txt after merge"),
            "remote content\n"
        );
    }

    #[test]
    fn pull_repo_with_auth_normal_merge_handles_autocrlf_true() {
        // Explicitly enable core.autocrlf=true to reproduce windows-latest runner behavior
        // across Linux, macOS, and Windows.
        let fixture = setup_diverged_normal_merge_fixture("true");
        let local_dir = &fixture.local_dir;
        let local_repo = &fixture.local_repo;
        let c_local = fixture.c_local;
        let c_remote = fixture.c_remote;

        // Concurrent branch switch right before ref advance must fail closed and roll back.
        let err = pull_repo_with_auth_with_pre_advance_hook(
            local_dir.path(),
            "origin",
            "main",
            GitAuthMaterial::default(),
            |r| {
                r.set_head("refs/heads/other")
                    .expect("switch HEAD to other");
            },
        )
        .expect_err("concurrent branch switch during normal merge pull must fail");
        assert!(
            matches!(err, TrackerError::GitError(_)),
            "expected GitError, got {err:?}"
        );
        assert!(
            err.to_string().contains("HEAD changed concurrently"),
            "unexpected error message: {err}"
        );
        assert_eq!(
            local_repo
                .find_reference("refs/heads/main")
                .expect("main ref")
                .target(),
            Some(c_local),
            "refs/heads/main must not advance past c_local"
        );
        assert_eq!(
            local_repo
                .find_reference("refs/heads/other")
                .expect("other ref")
                .target(),
            Some(c_local),
            "refs/heads/other must not advance past c_local"
        );
        assert!(
            !local_dir.path().join("remote.txt").exists(),
            "remote.txt must be rolled back after failed ref advance"
        );
        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("local.txt"))
                .expect("read local.txt")
                .replace("\r\n", "\n"),
            "local content\n",
            "local.txt must retain its c_local content"
        );

        // Switching HEAD back to main and pulling cleanly must complete the 2-parent merge.
        local_repo
            .set_head("refs/heads/main")
            .expect("switch HEAD back to main");
        let pulled = pull_repo_with_auth(
            local_dir.path(),
            "origin",
            "main",
            GitAuthMaterial::default(),
        )
        .expect("pull after switching back to main must succeed");
        assert!(pulled, "expected pull_repo_with_auth to return Ok(true)");

        let merged_commit = local_repo
            .find_reference("refs/heads/main")
            .expect("main ref after pull")
            .peel_to_commit()
            .expect("peel merged commit");
        assert_eq!(
            merged_commit.parent_count(),
            2,
            "expected 2-parent merge commit"
        );
        assert_eq!(
            merged_commit.parent_id(0).expect("parent 0"),
            c_local,
            "first merge parent must be c_local"
        );
        assert_eq!(
            merged_commit.parent_id(1).expect("parent 1"),
            c_remote,
            "second merge parent must be c_remote"
        );

        let merged_tree = merged_commit.tree().expect("merged commit tree");
        let remote_entry = merged_tree
            .get_path(Path::new("remote.txt"))
            .expect("remote.txt in merged tree");
        let remote_blob = local_repo
            .find_blob(remote_entry.id())
            .expect("remote.txt blob");
        assert_eq!(
            remote_blob.content(),
            b"remote content\n",
            "merge commit tree must store exact LF bytes for remote.txt"
        );

        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("local.txt"))
                .expect("read local.txt after merge")
                .replace("\r\n", "\n"),
            "local content\n"
        );
        assert_eq!(
            std::fs::read_to_string(local_dir.path().join("remote.txt"))
                .expect("read remote.txt after merge")
                .replace("\r\n", "\n"),
            "remote content\n"
        );
    }
}
