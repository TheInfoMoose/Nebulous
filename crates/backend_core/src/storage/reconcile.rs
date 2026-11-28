use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::error::{Result, TrackerError};
use crate::models::{
    ItemManifest, PhaseRegistryEntry, ProjectCounters, ScopeItems, ScopeRegistryEntry,
};
use crate::storage::id::parse_item_id_number;
use crate::storage::TrackerStorage;

/// Summary report returned by [`TrackerStorage::reconcile_indexes`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReconcileReport {
    pub phases_reconciled: usize,
    pub scopes_reconciled: usize,
    pub total_items: u32,
    pub completed_items: u32,
    pub counters: ProjectCounters,
    pub skipped_unsupported: Vec<String>,
    pub skipped_malformed: Vec<String>,
    pub duplicate_ids: Vec<String>,
}

impl TrackerStorage {
    /// Reconciles all `.tracker/` index files (`project.toml`, `phase.toml`, `scope.toml`)
    /// using `items/*/item.toml` as the authoritative source of truth.
    ///
    /// - Discovers any unregistered phase directories containing `phase.toml` and scope
    ///   directories containing `scope.toml`.
    /// - Rebuilds `scope.toml` `[items]` (`bugs` and `features` stubs) from `items/*/item.toml`.
    /// - Recomputes `phase.toml` `[summary]` (`total_items` and `completed_items`).
    /// - Reconciles `project.toml` `[counters]` so monotonic IDs never collide with existing items.
    pub fn reconcile_indexes(&self) -> Result<ReconcileReport> {
        self.with_write_lock(|_| {
            let mut project = self.read_project()?;
            let original_project = project.clone();
            let mut max_counters = project.counters.clone();
            let mut id_counts: HashMap<String, u32> = HashMap::new();
            let mut report = ReconcileReport::default();

            // Discover any phase directories on disk not yet listed in `project.phases.registry`
            let phases_root = self.phases_dir();
            if phases_root.is_dir() {
                let mut known_phase_ids: HashSet<String> = project
                    .phases
                    .registry
                    .iter()
                    .map(|p| p.id.clone())
                    .collect();

                let mut dir_names: Vec<String> = fs::read_dir(&phases_root)
                    .map_err(|source| crate::error::TrackerError::Io {
                        path: phases_root.clone(),
                        source,
                    })?
                    .flatten()
                    .filter(|e| e.path().is_dir() && e.path().join("phase.toml").is_file())
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect();
                dir_names.sort();

                for dir_name in dir_names {
                    let phase_toml_path = phases_root.join(&dir_name).join("phase.toml");
                    let Some(phase_manifest) =
                        try_read_manifest(self, &phase_toml_path, &mut report, |p| {
                            self.read_phase_from_path(p)
                        })?
                    else {
                        continue;
                    };
                    if !known_phase_ids.contains(&phase_manifest.phase.id) {
                        known_phase_ids.insert(phase_manifest.phase.id.clone());
                        project.phases.registry.push(PhaseRegistryEntry {
                            id: phase_manifest.phase.id,
                            title: phase_manifest.phase.title,
                            path: format!("phases/{dir_name}"),
                        });
                    }
                }
            }

            let mut valid_phases = Vec::with_capacity(project.phases.registry.len());

            for mut phase_entry in project.phases.registry.drain(..) {
                let phase_dir =
                    self.resolve_phase_path(&phase_entry.id, Some(&phase_entry.path))?;
                let phase_toml_path = phase_dir.join("phase.toml");
                if !phase_toml_path.is_file() {
                    continue;
                }

                let Some(mut phase_manifest) =
                    try_read_manifest(self, &phase_toml_path, &mut report, |p| {
                        self.read_phase_from_path(p)
                    })?
                else {
                    valid_phases.push(phase_entry);
                    continue;
                };
                let original_phase_manifest = phase_manifest.clone();
                // Keep project phase title in sync with authoritative phase.toml title
                phase_entry.title = phase_manifest.phase.title.clone();

                // Discover any domain scope directories on disk not yet in `phase.scopes.manifest`
                let domains_dir = phase_dir.join("domains");
                if domains_dir.is_dir() {
                    let mut known_scope_ids: HashSet<String> = phase_manifest
                        .scopes
                        .manifest
                        .iter()
                        .map(|s| s.id.clone())
                        .collect();

                    let mut scope_dirs: Vec<String> = fs::read_dir(&domains_dir)
                        .map_err(|source| crate::error::TrackerError::Io {
                            path: domains_dir.clone(),
                            source,
                        })?
                        .flatten()
                        .filter(|e| e.path().is_dir() && e.path().join("scope.toml").is_file())
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect();
                    scope_dirs.sort();

                    for dir_name in scope_dirs {
                        let scope_toml_path = domains_dir.join(&dir_name).join("scope.toml");
                        let Some(scope_manifest) =
                            try_read_manifest(self, &scope_toml_path, &mut report, |p| {
                                self.read_scope_from_path(p)
                            })?
                        else {
                            continue;
                        };
                        if !known_scope_ids.contains(&scope_manifest.scope.id) {
                            known_scope_ids.insert(scope_manifest.scope.id.clone());
                            let scope_type = scope_manifest
                                .scope
                                .bound_component
                                .as_deref()
                                .and_then(|cid| project.components.find(cid))
                                .or_else(|| project.components.find(&scope_manifest.scope.id))
                                .or_else(|| project.components.find(&scope_manifest.scope.target))
                                .map(|c| c.component_type.clone())
                                .unwrap_or_else(|| {
                                    infer_default_scope_type(&scope_manifest.scope.id)
                                });
                            phase_manifest.scopes.manifest.push(ScopeRegistryEntry {
                                id: scope_manifest.scope.id.clone(),
                                scope_type,
                                path: format!("domains/{dir_name}"),
                            });
                        }
                    }
                }

                let mut phase_total_items: u32 = 0;
                let mut phase_completed_items: u32 = 0;
                let mut valid_scopes = Vec::with_capacity(phase_manifest.scopes.manifest.len());

                for scope_entry in phase_manifest.scopes.manifest.drain(..) {
                    let scope_dir = self.resolve_scope_path(
                        &phase_dir,
                        &scope_entry.id,
                        Some(&scope_entry.path),
                    )?;
                    let scope_toml_path = scope_dir.join("scope.toml");
                    if !scope_toml_path.is_file() {
                        continue;
                    }

                    let Some(mut scope_manifest) =
                        try_read_manifest(self, &scope_toml_path, &mut report, |p| {
                            self.read_scope_from_path(p)
                        })?
                    else {
                        valid_scopes.push(scope_entry);
                        continue;
                    };
                    let original_scope_manifest = scope_manifest.clone();
                    let items_dir = scope_dir.join("items");

                    let (items, scope_completed) = collect_authoritative_items(
                        self,
                        &items_dir,
                        &mut max_counters,
                        &mut report.skipped_unsupported,
                        &mut report.skipped_malformed,
                        &mut id_counts,
                    )?;

                    let scope_item_count = items.iter().count() as u32;
                    phase_total_items += scope_item_count;
                    phase_completed_items += scope_completed;

                    scope_manifest.items = items;

                    if scope_manifest != original_scope_manifest {
                        self.write_scope_to_path(&scope_toml_path, &scope_manifest)?;
                    }
                    report.scopes_reconciled += 1;
                    valid_scopes.push(scope_entry);
                }

                phase_manifest.scopes.manifest = valid_scopes;
                phase_manifest.summary.total_items = phase_total_items;
                phase_manifest.summary.completed_items = phase_completed_items;

                if phase_manifest != original_phase_manifest {
                    self.write_phase_to_path(&phase_toml_path, &phase_manifest)?;
                }

                report.phases_reconciled += 1;
                report.total_items += phase_total_items;
                report.completed_items += phase_completed_items;
                valid_phases.push(phase_entry);
            }

            project.phases.registry = valid_phases;
            if !project
                .phases
                .registry
                .iter()
                .any(|p| p.id == project.project.active_phase)
            {
                if let Some(first) = project.phases.registry.first() {
                    project.project.active_phase = first.id.clone();
                }
            }

            project.counters.merge_max(&max_counters);
            report.counters = project.counters.clone();
            report.skipped_unsupported.sort();
            report.skipped_unsupported.dedup();
            report.skipped_malformed.sort();
            report.skipped_malformed.dedup();
            report.duplicate_ids = id_counts
                .into_iter()
                .filter_map(|(id, count)| (count > 1).then_some(id))
                .collect();
            report.duplicate_ids.sort();

            if project != original_project {
                self.write_project(&project)?;
            }

            Ok(report)
        })
    }
}

fn try_read_manifest<T>(
    storage: &TrackerStorage,
    path: &Path,
    report: &mut ReconcileReport,
    reader: impl FnOnce(&Path) -> Result<T>,
) -> Result<Option<T>> {
    match reader(path) {
        Ok(manifest) => Ok(Some(manifest)),
        Err(TrackerError::UnsupportedSchema { .. }) => {
            report
                .skipped_unsupported
                .push(tracker_relative(storage, path));
            Ok(None)
        }
        Err(TrackerError::TomlDeserialize { .. }) => {
            report
                .skipped_malformed
                .push(tracker_relative(storage, path));
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

fn tracker_relative(storage: &TrackerStorage, path: &Path) -> String {
    path.strip_prefix(storage.tracker_dir())
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn collect_authoritative_items(
    storage: &TrackerStorage,
    items_dir: &Path,
    max_counters: &mut ProjectCounters,
    skipped: &mut Vec<String>,
    malformed: &mut Vec<String>,
    id_counts: &mut HashMap<String, u32>,
) -> Result<(ScopeItems, u32)> {
    let mut items = ScopeItems::default();
    let mut completed_count: u32 = 0;

    if !items_dir.is_dir() {
        return Ok((items, completed_count));
    }

    let entries = fs::read_dir(items_dir).map_err(|source| TrackerError::Io {
        path: items_dir.to_path_buf(),
        source,
    })?;

    let mut item_dirs: Vec<std::path::PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    item_dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let mut parsed_items: Vec<(bool, ItemManifest)> = Vec::new();

    for item_dir in item_dirs {
        let dir_name = item_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();

        if let Some((kind, num)) = parse_item_id_number(&dir_name) {
            let slot = max_counters.get_mut(kind);
            *slot = (*slot).max(num);
        }

        let item_toml_path = item_dir.join("item.toml");
        if !item_toml_path.is_file() {
            continue;
        }

        let manifest = match storage.read_versioned::<ItemManifest>(&item_toml_path) {
            Ok(manifest) => manifest,
            Err(TrackerError::UnsupportedSchema { .. }) => {
                skipped.push(tracker_relative(storage, &item_toml_path));
                continue;
            }
            Err(TrackerError::TomlDeserialize { .. }) => {
                malformed.push(tracker_relative(storage, &item_toml_path));
                continue;
            }
            Err(err) => return Err(err),
        };

        if let Some((kind, num)) = parse_item_id_number(&manifest.item.id) {
            let slot = max_counters.get_mut(kind);
            *slot = (*slot).max(num);
        }

        *id_counts.entry(manifest.item.id.clone()).or_insert(0) += 1;
        let is_canonical_dir = dir_name == manifest.item.id;
        parsed_items.push((is_canonical_dir, manifest));
    }

    // Prefer canonical directory names (`items/<ITEM_ID>`) if duplicate IDs exist across subdirectories
    parsed_items.sort_by(|(canon_a, _), (canon_b, _)| canon_b.cmp(canon_a));

    let mut seen_ids = HashSet::new();
    for (_, manifest) in parsed_items {
        if !seen_ids.insert(manifest.item.id.clone()) {
            continue;
        }

        if manifest.item.status.is_completed() {
            completed_count += 1;
        }

        let stub = manifest.to_stub();
        items.insert(manifest.item.item_type, stub);
    }

    Ok((items, completed_count))
}

pub(crate) fn infer_default_scope_type(scope_id: &str) -> String {
    match scope_id {
        "inbox" => "inbox".to_string(),
        s if s.ends_with("_cli") || s == "cli" => "cli_crate".to_string(),
        s if s.ends_with("_interface") || s.ends_with("_ui") || s == "gui" => {
            "ui_crate".to_string()
        }
        _ => "rust_crate".to_string(),
    }
}
