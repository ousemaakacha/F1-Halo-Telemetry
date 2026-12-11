use super::*;
use crate::intelligence::{
    analysis::Config,
    recorder_control::{Mode, Preferences, RecorderService},
    segmented::RecordingOptions,
    synthetic,
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "rie-storage-{}-{}-{}",
            std::process::id(),
            crate::runtime::unix_ms().unwrap_or(0),
            NEXT.fetch_add(1, SeqCst)
        ));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
    fn capture(&self, frames: usize) -> PathBuf {
        let mut service = RecorderService::start(
            Preferences {
                mode: Mode::Manual,
                directory: self.0.clone(),
                options: RecordingOptions {
                    segment_bytes: 16_384,
                    session_bytes: 8 * 1024 * 1024,
                    min_free_bytes: 0,
                    raw_udp: false,
                    normalized_frames: true,
                },
                storage: Options {
                    budget_bytes: None,
                    reserve_bytes: 0,
                },
            },
            Config::default(),
            None,
            None,
            Arc::new(AtomicU64::new(0)),
            Instant::now(),
        )
        .unwrap();
        service.start_manual().unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !service.status().recording {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
        let path = service.status().path.unwrap();
        for frame in synthetic::session().into_iter().take(frames) {
            service.feed().frame(frame);
        }
        service.finish().unwrap();
        assert!(service.status().verified);
        path
    }
    fn handle(&self) -> (Service, Handle) {
        let service = Service::start(
            self.0.clone(),
            Options {
                budget_bytes: None,
                reserve_bytes: 0,
            },
        )
        .unwrap();
        let handle = service.handle.clone();
        (service, handle)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        assert_eq!(
            self.0.parent().unwrap(),
            fs::canonicalize(std::env::temp_dir()).unwrap()
        );
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn catalog(directory: &Directory) -> Catalog {
    scan(&directory.0, &Options::default(), 1, None).unwrap()
}

#[test]
fn inventory_counts_multisegment_groups_metadata_unknown_files_and_nested_assets_once() {
    let directory = Directory::new();
    let path = directory.capture(100);
    fs::create_dir(directory.0.join("assets")).unwrap();
    fs::write(directory.0.join("assets/picture.bin"), [1; 123]).unwrap();
    let catalog = catalog(&directory);
    assert_eq!(catalog.sessions.len(), 1);
    let session = &catalog.sessions[0];
    assert!(session.segments > 1 && session.complete && session.verified);
    assert_eq!(session.frames, 100);
    assert!(session.deletion_block.is_none());
    assert_eq!(catalog.unclassified_bytes, 123);
    assert_eq!(catalog.used_bytes, session.bytes + 123);
    assert_eq!(catalog.reclaimable_bytes, session.bytes);
    assert_eq!(session.root, path.canonicalize().unwrap());
}

#[test]
fn inventory_snapshot_handle_does_not_block_atomic_recorder_finalization() {
    let directory = Directory::new();
    let mut service = RecorderService::start(
        Preferences {
            mode: Mode::Manual,
            directory: directory.0.clone(),
            options: RecordingOptions {
                min_free_bytes: 0,
                ..Default::default()
            },
            storage: Options {
                budget_bytes: None,
                reserve_bytes: 0,
            },
        },
        Config::default(),
        None,
        None,
        Arc::new(AtomicU64::new(0)),
        Instant::now(),
    )
    .unwrap();
    service.start_manual().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !service.status().recording {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(2));
    }
    let path = service.status().path.unwrap();
    let reader = platform::snapshot_file(&super::super::segmented::manifest_path(&path)).unwrap();
    service.feed().frame(synthetic::session()[0].clone());
    service.stop_manual().unwrap();
    service.finish().unwrap();
    assert!(
        service.status().capture.as_ref().unwrap().complete,
        "{:?}",
        service.status()
    );
    assert!(service.status().verified);
    drop(reader);
}

#[test]
fn user_protection_persists_and_compiled_regression_protection_cannot_be_removed() {
    let directory = Directory::new();
    directory.capture(2);
    let id = catalog(&directory).sessions[0].capture_id.clone();
    write_registry(
        &directory.0,
        &Registry {
            schema_version: 1,
            protected: BTreeSet::from([id.clone()]),
        },
    )
    .unwrap();
    let protected = catalog(&directory);
    assert!(protected.sessions[0].protected);
    assert_eq!(protected.reclaimable_bytes, 0);
    let (_service, handle) = directory.handle();
    assert!(handle.preview_now(vec![id]).is_err());
    let seed: serde_json::Value = serde_json::from_str(include_str!(
        "../../../validation/protected-datasets-v7.3.json"
    ))
    .unwrap();
    assert!(
        seed["captures"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["capture_id"] == "18f0028e4261cd54-20c0")
    );
    assert!(locked_ids().contains("18f0028e4261cd54-20c0"));
    assert!(!locked_paths().is_empty());
}

#[test]
fn incomplete_capture_remains_visible_and_corrupt_manifest_is_non_deletable() {
    let directory = Directory::new();
    let path = directory.capture(3);
    super::super::segmented::mark_incomplete(&path, "synthetic resource exhaustion").unwrap();
    let partial = catalog(&directory);
    assert!(!partial.sessions[0].complete);
    assert!(partial.incomplete_bytes > 0);
    let manifest = super::super::segmented::manifest_path(&path);
    fs::write(&manifest, b"invalid").unwrap();
    let broken = catalog(&directory);
    assert!(broken.sessions.is_empty());
    assert!(!broken.errors.is_empty());
    assert_eq!(broken.reclaimable_bytes, 0);
}

#[test]
fn hard_links_are_counted_once_and_block_capture_cleanup() {
    let directory = Directory::new();
    let path = directory.capture(2);
    let before = catalog(&directory).used_bytes;
    fs::hard_link(&path, directory.0.join("shared.bin")).unwrap();
    let linked = catalog(&directory);
    assert_eq!(linked.used_bytes, before);
    assert_eq!(linked.reclaimable_bytes, 0);
    assert!(
        linked.sessions[0]
            .deletion_block
            .as_ref()
            .unwrap()
            .contains("hard link")
    );
}

#[test]
fn capture_exports_are_associated_by_id_and_unresolved_json_blocks_cleanup() {
    let directory = Directory::new();
    let path = directory.capture(2);
    let report = read_json(&sidecar(&path, ".run.json")).unwrap();
    fs::write(
        directory.0.join("different-name.report.json"),
        serde_json::to_vec(&report).unwrap(),
    )
    .unwrap();
    let linked = catalog(&directory);
    assert!(
        linked.sessions[0]
            .files
            .iter()
            .any(|f| f.name == "different-name.report.json")
    );
    fs::hard_link(
        directory.0.join("different-name.report.json"),
        directory.0.join("shared-export.report.json"),
    )
    .unwrap();
    assert_eq!(
        catalog(&directory).sessions[0].deletion_block.as_deref(),
        Some("Reparse point or hard link")
    );
    fs::write(directory.0.join("unresolved.json"), b"{}").unwrap();
    assert_eq!(catalog(&directory).reclaimable_bytes, 0);
}

#[test]
fn traversal_manifest_and_ambiguous_root_are_rejected_without_following_external_files() {
    let directory = Directory::new();
    let outside = Directory::new();
    let path = directory.capture(2);
    fs::write(outside.0.join("keep.bin"), b"keep").unwrap();
    let manifest = super::super::segmented::manifest_path(&path);
    let mut value = read_json(&manifest).unwrap();
    value["segments"][0]["file"] = "../keep.bin".into();
    fs::write(&manifest, serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(catalog(&directory).sessions.is_empty());
    assert_eq!(fs::read(outside.0.join("keep.bin")).unwrap(), b"keep");
    let ambiguous = PathBuf::from(format!("{}\\..", directory.0.display()));
    assert!(platform::anchor(&ambiguous).is_err());
}

#[cfg(windows)]
#[test]
fn junction_archive_is_rejected_and_target_data_survives() {
    use std::os::windows::process::CommandExt;
    let directory = Directory::new();
    let outside = Directory::new();
    fs::write(outside.0.join("keep.bin"), b"keep").unwrap();
    let junction = directory.0.join("junction");
    let quote = |p: &Path| {
        p.to_string_lossy()
            .trim_start_matches("\\\\?\\")
            .replace('\'', "''")
    };
    let script = format!(
        "$ErrorActionPreference='Stop'; New-Item -ItemType Junction -Path '{}' -Target '{}' | Out-Null",
        quote(&junction),
        quote(&outside.0)
    );
    let result = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x08000000)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(scan(&junction, &Options::default(), 1, None).is_err());
    assert!(platform::anchor(&junction).is_err());
    assert_eq!(fs::read(outside.0.join("keep.bin")).unwrap(), b"keep");
    fs::remove_dir(&junction).unwrap();
    assert!(outside.0.join("keep.bin").exists());
}

#[cfg(windows)]
#[test]
fn reviewed_cleanup_deletes_only_selected_unprotected_synthetic_group() {
    let directory = Directory::new();
    let first = directory.capture(2);
    let second = directory.capture(3);
    let (_service, handle) = directory.handle();
    let data = catalog(&directory);
    let selected = data
        .sessions
        .iter()
        .find(|s| s.root == first.canonicalize().unwrap())
        .unwrap();
    handle
        .preview_now(vec![selected.capture_id.clone()])
        .unwrap();
    let preview = handle.status().preview.unwrap();
    assert!(preview.irreversible);
    assert!(preview.bytes > 0);
    let result = handle.delete_now(preview.token).unwrap();
    assert!(result.contains("Remaining: . Errors: "), "{result}");
    assert!(!first.exists());
    assert!(second.exists());
    let remaining = catalog(&directory);
    assert_eq!(remaining.sessions.len(), 1);
    assert!(remaining.sessions[0].verified);
}

#[test]
fn cleanup_rechecks_protection_file_identity_and_active_capture_lease() {
    let directory = Directory::new();
    let path = directory.capture(2);
    let id = catalog(&directory).sessions[0].capture_id.clone();
    let (_service, handle) = directory.handle();
    handle.preview_now(vec![id.clone()]).unwrap();
    let token = handle.status().preview.unwrap().token;
    let lease = handle
        .prepare(
            &directory.0.join("another.f1rie"),
            &Options {
                budget_bytes: None,
                reserve_bytes: 0,
            },
        )
        .unwrap();
    assert!(handle.delete_now(token).is_err());
    drop(lease);
    handle.preview_now(vec![id.clone()]).unwrap();
    let token = handle.status().preview.unwrap().token;
    write_registry(
        &directory.0,
        &Registry {
            schema_version: 1,
            protected: BTreeSet::from([id]),
        },
    )
    .unwrap();
    assert!(handle.delete_now(token).is_err());
    assert!(path.exists());
}

#[test]
fn locked_registry_rejects_protection_added_after_preview_and_denies_writers() {
    let directory = Directory::new();
    let path = directory.capture(2);
    let id = catalog(&directory).sessions[0].capture_id.clone();
    let (_service, handle) = directory.handle();
    handle.preview_now(vec![id.clone()]).unwrap();
    assert!(handle.status().preview.is_some());
    write_registry(
        &directory.0,
        &Registry {
            schema_version: 1,
            protected: BTreeSet::from([id.clone()]),
        },
    )
    .unwrap();
    let registry_path = directory.0.join(REGISTRY);
    let locked = platform::lock(&registry_path, false).unwrap();
    assert!(check_locked_protection(&locked, &[id]).is_err());
    assert!(OpenOptions::new().write(true).open(&registry_path).is_err());
    assert!(path.exists());
    assert!(sidecar(&path, ".run.json").exists());
}

#[test]
fn changed_data_after_preview_aborts_cleanup_and_preserves_every_file() {
    let directory = Directory::new();
    let path = directory.capture(2);
    let id = catalog(&directory).sessions[0].capture_id.clone();
    let (_service, handle) = directory.handle();
    handle.preview_now(vec![id]).unwrap();
    let token = handle.status().preview.unwrap().token;
    OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(b"changed")
        .unwrap();
    assert!(handle.delete_now(token).is_err());
    assert!(path.exists());
    assert!(sidecar(&path, ".run.json").exists());
}

#[test]
fn resource_policies_use_controlled_values_without_filling_a_disk() {
    let options = Options::default();
    let budget = options.budget_bytes.unwrap();
    assert!(
        options
            .preflight(0, options.reserve_bytes + FINALIZATION_MARGIN)
            .is_ok()
    );
    assert!(
        options
            .preflight(0, options.reserve_bytes + FINALIZATION_MARGIN - 1)
            .unwrap_err()
            .to_string()
            .contains("free disk space")
    );
    assert!(
        options
            .preflight(budget, u64::MAX)
            .unwrap_err()
            .to_string()
            .contains("global archive budget")
    );
    let guard = Guard {
        other_bytes: Arc::new(AtomicU64::new(100)),
        valid: Arc::new(AtomicBool::new(true)),
        limit: Arc::new(AtomicU64::new(FINALIZATION_MARGIN + 1000)),
        reserve: Arc::new(AtomicU64::new(0)),
        clock: Instant::now(),
        updated_us: Arc::new(AtomicU64::new(0)),
    };
    assert!(guard.check(400, 500).is_ok());
    assert!(guard.check(400, 501).is_err());
    guard.other_bytes.store(FINALIZATION_MARGIN + 1000, SeqCst);
    assert!(guard.check_finalization(1, 1).is_err());
    guard.limit.store(0, SeqCst);
    assert!(guard.check(u64::MAX, 0).is_ok());
}

#[test]
fn legacy_settings_keep_capture_limits_and_default_global_storage_options() {
    let settings: crate::settings::Settings = serde_json::from_str(
        r#"{"recording":{"min_free_bytes":67108864},"recording_directory":"custom"}"#,
    )
    .unwrap();
    assert_eq!(settings.recording.min_free_bytes, 64 * 1024 * 1024);
    assert_eq!(settings.recording.session_bytes, 4 * 1024 * 1024 * 1024);
    assert_eq!(settings.storage, Options::default());
    let again: crate::settings::Settings =
        serde_json::from_value(serde_json::to_value(&settings).unwrap()).unwrap();
    assert_eq!(settings.storage, again.storage);
    assert_eq!(timestamp(0), "1970-01-01 00:00:00 UTC");
    assert_eq!(timestamp(1796939061343), "2026-12-10 21:44:21 UTC");
}
