# pilot-link-rs
A HotSync toolset for Palm OS PDA written with Rust.

## List RAM databases over Direct Serial

Connect the handheld's serial cradle or cable and free the port if another HotSync manager is using it. Run the command with the actual serial port name:

```sh
cargo run --bin pilot-link -- list --port COM8 --max-baud 9600
cargo run --bin pilot-link -- list --port /dev/pts/1 --max-baud 9600
```

When the command is waiting, open HotSync on the handheld, select **Local → Direct Serial**, and tap the HotSync button. A successful sync prints the ROM and available DLP versions, the database names, types and creators, and a count of the RAM databases on card 0. Bytes outside printable ASCII appear as `\xNN`. The command prints the inventory after the handheld confirms the end of the sync.

Use `--timeout-secs <seconds>` to change the timeout for the handshake and each DLP command from 30 seconds. Use `--max-baud <rate>` to cap the negotiated speed. The handshake starts at 9600 baud and the default upper limit is 115200 baud. Device and transport errors are reported on stderr with exit code 1. Invalid command-line arguments exit with code 2.

## Fetch or back up RAM databases

Choose a trusted, private parent directory on a local disk. Each command creates a **new** directory. Start Direct Serial HotSync as for `list` above. The same timeout and baud options apply.

```sh
cargo run --bin pilot-link -- fetch --port COM13 --name MemoDB --output ./memo-01
cargo run --bin pilot-link -- backup --port /dev/pts/1 --output ./backup-01
```

`fetch` requires an exact, unique ASCII name (1–31 bytes). `backup` reads card 0 RAM, skipping Unsaved Preferences, system creators (`ppp_`, `u8EZ`, `PMHa`, `PMNe`, `Fnt1`, `modm`, `a68k`) and unsupported launchable PQA databases. It reports exclusions and counts. Both commands request read-only access **including private records**. Files are unencrypted. Protect incomplete directories just as carefully as successful backups.

Record databases produce PDB files and resource databases produce PRC files. Filename bytes outside ASCII letters, digits, spaces, hyphens and underscores use %HH escapes. The original database name stays in the header. Reserved names, case collisions and linked parent directories are rejected. The reader supports classic DLP items up to 65535 bytes and up to 64 MiB of data per database. It preserves Palm calendar fields without applying the host time zone.

Only use an output directory after a successful exit (0). Existing directories are never reused. A failed transfer exits with 1 and leaves a `.incomplete` marker alongside any partial data. Retry with a new directory. Keep other processes from changing the destination during transfer. Completion requires all file writes and a successful EndOfSync. This workflow does not install or restore data.

## Install and restore synthetic test databases

Use **only a disposable CloudpilotEmu HandEra 330 session** with Palm OS 3.5.2 and DLP 1.2. Save and test a clean snapshot first. Confirm the virtual serial pair or PTY and check the RAM inventory with `list`. The version check cannot distinguish an emulator from a real handheld. Keep the source directory private and unchanged during preflight.

Put only synthetic M4-format samples in a dedicated directory. Use printable ASCII names, type `DATA`, creator `M4aa` or `M5aa`, and ordinary records or non-executable `TEST` resources. Only the resource and backup database flags are supported. Record IDs must be nonzero and unique. After protocol overhead, classic PADP allows up to 65,521 bytes per record, 65,519 per resource and 65,525 per information block.

```sh
cargo run --bin pilot-link -- install --port COM13 --input ./samples/M5Records.pdb
cargo run --bin pilot-link -- restore --port /dev/pts/1 --input ./samples
```

Each command needs a separate Direct Serial HotSync. Both default to **preflight only**. To write, repeat the chosen command with `--apply`. The command rechecks all inputs and the target inventory before creating any databases. Restore processes top-level PDB and PRC files in sorted path order. It uses the header name, rejects linked paths and incomplete backups, and refuses the whole batch on a name collision. It never replaces or deletes a database.

Each new database is read back before the next one starts. Success requires a matching read-back and confirmed EndOfSync. Palm OS manages timestamps and modification numbers. Reconnect with `list` and `fetch` to check the result independently.

A batch can partially succeed. On failure, use the printed plan and verified count to identify completed entries. A possibly partial database may already exist. If session completion is unknown, even verified writes may have persisted. Reconnect for read-only inspection, then reload the clean snapshot in a fresh session before retrying.

## Build and test

From the repository root, run the same commands used by CI.

```sh
cargo build --verbose
cargo test --verbose
```

For Direct Serial regression testing, use CloudpilotEmu on Debian WSL2 with a Linux PTY. For handheld testing, run the Linux build in Debian WSL2 and bridge its PTY to the Windows host's physical serial port. The `/dev/pts/1` example above stands for the PTY assigned by that bridge. On Windows, use a SerialLoom virtual COM pair for CloudpilotEmu. See the [Palm OS testing guide](tools/palm-os/README.md#direct-serial-hotsync-驗證) for the test setup.
