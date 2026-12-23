# SigmaOS-zfs-progs

Low-level ZFS command wrapper for SigmaOS — a Rust CLI that passes
allowlisted `zfs`/`zpool` subcommands through with dataset-name
validation and consistent error handling.

- **Category:** Filesystems
- **Engine:** filesystem
- **Language:** Rust

## Commands

```sh
sigmaos-zfs-progs zfs <cmd> [args...]     Allowlisted `zfs` subcommand
sigmaos-zfs-progs zpool <cmd> [args...]   Allowlisted `zpool` subcommand
sigmaos-zfs-progs status                  zpool status
sigmaos-zfs-progs scrub <pool>            Start a pool scrub
sigmaos-zfs-progs datasets                List datasets
sigmaos-zfs-progs snapshots <dataset>     List snapshots of a dataset
```

## Behavior

- `zfs` passthrough covers list/get/set/snapshot/rollback/clone/
  destroy/rename/mount/send/recv/etc.; `zpool` covers status/scrub/
  import/export/iostat/history/etc. Unknown verbs are rejected.
- `dataset`, `dataset@snapshot`, and pool names are validated before
  dispatch; malformed names exit `2`.
- Requires `zfs-utils`; exits `1` with install hint when `zfs`/`zpool`
  is absent.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --offline
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: pool create/destroy conveniences
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-zfs](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs) - High-level dataset/snapshot manager
- [SigmaOS-zfs-snapshots](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-snapshots) - Snapshot scheduling
- [SigmaOS-btrfs-subvols](https://github.com/AaryanSinghChauhan09/SigmaOS-btrfs-subvols) - Btrfs subvolume manager
- [SigmaOS-fs-admin](https://github.com/AaryanSinghChauhan09/SigmaOS-fs-admin) - Filesystem management
