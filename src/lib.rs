#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-zfs-progs — low-level ZFS command wrapper for SigmaOS.
//!
//! Thin, SigmaOS-native pass-through to `zpool` and `zfs` with
//! consistent error handling and a few convenience summaries.
//!
//! Library layer holds pure helpers (argument validation, pool/dataset
//! name checks); the binary dispatches subcommands.

/// Validate a ZFS pool name: starts with a letter, then alnum/`_`/`-`/`:`.
pub fn valid_pool_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':')) && name.len() <= 256
}

/// Validate a dataset name (`pool` or `pool/path/...`), no snapshot `@`.
pub fn valid_dataset_name(name: &str) -> bool {
    if name.is_empty() || name.contains('@') {
        return false;
    }
    let mut parts = name.split('/');
    match parts.next() {
        Some(pool) if valid_pool_name(pool) => {}
        _ => return false,
    }
    parts.all(|p| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    })
}

/// True when `arg` looks like a `dataset@snapshot` identifier.
pub fn is_snapshot_ref(arg: &str) -> bool {
    arg.split_once('@')
        .is_some_and(|(ds, snap)| !ds.is_empty() && !snap.is_empty() && valid_dataset_name(ds))
}

/// Commands allowed for the raw `zfs` passthrough (read-mostly plus
/// mutating verbs users legitimately need; destructive `destroy`
/// still allowed — it is the tool's purpose).
pub const ZFS_PASSTHROUGH: &[&str] = &[
    "list", "get", "set", "snapshot", "rollback", "clone", "destroy", "rename", "mount", "unmount",
    "hold", "release", "allow", "unallow", "create", "recv", "send", "bookmark", "upgrade",
];

/// Commands allowed for the raw `zpool` passthrough.
pub const ZPOOL_PASSTHROUGH: &[&str] = &[
    "status",
    "list",
    "get",
    "set",
    "scrub",
    "resilver",
    "checkpoint",
    "clear",
    "history",
    "events",
    "iostat",
    "import",
    "export",
    "create",
    "destroy",
    "offline",
    "online",
    "attach",
    "detach",
    "add",
    "remove",
    "replace",
    "split",
    "reguid",
];

/// Whether `cmd` is permitted in the passthrough allowlist.
pub fn passthrough_allowed(kind: &str, cmd: &str) -> bool {
    match kind {
        "zfs" => ZFS_PASSTHROUGH.contains(&cmd),
        "zpool" => ZPOOL_PASSTHROUGH.contains(&cmd),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_names() {
        assert!(valid_pool_name("tank"));
        assert!(valid_pool_name("tank-01"));
        assert!(valid_pool_name("rpool:zone"));
        assert!(!valid_pool_name("1tank"));
        assert!(!valid_pool_name(""));
        assert!(!valid_pool_name("ta nk"));
        assert!(!valid_pool_name("tank/home"));
    }

    #[test]
    fn dataset_names() {
        assert!(valid_dataset_name("tank"));
        assert!(valid_dataset_name("tank/home/user"));
        assert!(valid_dataset_name("tank/data-2024.v2"));
        assert!(!valid_dataset_name(""));
        assert!(!valid_dataset_name("tank@snap"));
        assert!(!valid_dataset_name("1bad/ds"));
        assert!(!valid_dataset_name("tank//home"));
    }

    #[test]
    fn snapshot_refs() {
        assert!(is_snapshot_ref("tank/home@auto-1"));
        assert!(!is_snapshot_ref("tank/home"));
        assert!(!is_snapshot_ref("@snap"));
        assert!(!is_snapshot_ref("tank@"));
    }

    #[test]
    fn passthrough_allowlist() {
        assert!(passthrough_allowed("zfs", "list"));
        assert!(passthrough_allowed("zfs", "destroy"));
        assert!(passthrough_allowed("zpool", "scrub"));
        assert!(!passthrough_allowed("zfs", "bogus-cmd"));
        assert!(!passthrough_allowed("evil", "list"));
    }

    #[test]
    fn pool_name_length_boundary() {
        // Arrange
        let long = "a".repeat(257);
        let ok = "a".repeat(256);
        // Act / Assert
        assert!(!valid_pool_name(&long));
        assert!(valid_pool_name(&ok));
    }

    #[test]
    fn dataset_rejects_snapshot_at_sign() {
        // Arrange / Act / Assert
        assert!(!valid_dataset_name("tank/home@snap"));
        assert!(valid_dataset_name("tank/home"));
    }

    #[test]
    fn snapshot_ref_requires_valid_dataset_part() {
        // Arrange / Act / Assert
        assert!(!is_snapshot_ref("1bad/ds@snap"));
        assert!(is_snapshot_ref("tank/ds@snap-1"));
    }

    #[test]
    fn passthrough_lists_have_no_duplicates() {
        // Arrange
        let mut z = ZFS_PASSTHROUGH.to_vec();
        z.sort();
        z.dedup();
        // Act / Assert
        assert_eq!(z.len(), ZFS_PASSTHROUGH.len());
    }

    #[test]
    fn passthrough_unknown_kind_rejected() {
        // Arrange / Act / Assert
        assert!(!passthrough_allowed("mount", "list"));
        assert!(!passthrough_allowed("", "list"));
        assert!(!passthrough_allowed("zfs", "bogus"));
    }

    #[test]
    fn dataset_nested_and_versioned_names() {
        // Arrange / Act / Assert
        assert!(valid_dataset_name("tank/a/b/c"));
        assert!(!valid_dataset_name("tank/a//b"));
        assert!(valid_dataset_name("tank/v1.2_data"));
    }
}
