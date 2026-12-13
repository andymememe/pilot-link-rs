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

## Read RAM databases over Network HotSync

For `list`, `fetch` and `backup`, pass `net:` followed by the **local IPv4 address of the computer running the CLI**. Start the command first. The CLI accepts one connection on TCP 14238, prints the peer address on stderr, and exits after that operation. Start another command and tap HotSync again to reconnect.

```sh
cargo run --bin pilot-link -- list --port net:127.0.0.1
cargo run --bin pilot-link -- fetch --name NetworkDB --output ./network-01 --port net:127.0.0.1
cargo run --bin pilot-link -- backup --output ./network-backup-01 --port net:127.0.0.1
```

For the [emulator setup](tools/palm-os/README.md), enable CloudpilotEmu network redirection to a local proxy or Palm OS Simulator NetLib redirection. In HotSync choose **Modem Sync Prefs → Network**, set **Primary PC Address** to `127.0.0.1`, select **Modem** and tap the sync icon. Keep the proxy or simulator and CLI on the same host. Windows GNU and Debian WSL2 have been tested with CloudpilotEmu 2.3.0 (Sony CLIÉ T615C, OS 4.1) and Palm OS Simulator (Tungsten T, OS 5.0, Wine on Linux).

**Use an isolated network only.** NetSync does not authenticate the peer or encrypt data. The first connection takes the session. For any non-loopback use, restrict inbound TCP 14238 to the test device in the host firewall before starting, bind to the reachable host interface, and enter that address on the Palm. Check the reported peer. WSL2 loopback tests do not establish LAN reachability. Exit the command and remove any temporary firewall rule after testing. No USB driver, administrator privileges or automatic firewall changes are required by the listener. Verified interoperability is limited to the emulator configurations above.

There is no UDP discovery, wildcard bind, baud negotiation or network support for `install`, `restore` or `sync`. The timeout covers accepting and handshaking together, then each DLP command separately. If the port is busy, stop the competing HotSync manager or probe. On timeout check the Palm is awake, the IP address and redirection settings. Use a fresh output directory after an interrupted transfer. Backups can include private data.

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

## Sync a disposable Palm backup

Use a dedicated directory on a local filesystem and a separate HandEra 330
emulator copy. Keep a tested copy of the original session and the entire
host directory before applying changes. Give each snapshot family a distinct
source ID. ROM and DLP version checks cannot distinguish identical devices.
Keep the device and directory exclusively available until the command exits.

```sh
pilot-link sync --port COM13 --root ./sync --source handera-test
pilot-link sync --port COM13 --root ./sync --source handera-test --init --apply
pilot-link sync --port COM13 --root ./sync --source handera-test --apply
pilot-link sync --port COM13 --root ./sync --source handera-test --apply --allow-overwrite
pilot-link sync --port COM13 --root ./sync --source handera-test --apply --allow-delete
```

Start HotSync for each invocation. Substitute the Linux PTY for COM13 on
WSL2. Preview leaves the directory untouched. Initialize only an empty or
missing directory. Each run reads all eligible RAM databases twice using
the backup filters, compares full exports and checks the inventory again.
Allow time for both passes, memory for several full copies and disk space
for each complete new version. The only comparison exception is the
modification time and counter of Saved Preferences (sprf/psys). Its original
bytes and full SHA-256 are retained.

The first field of CURRENT selects the active directory, e.g. `1` selects
`v1/files`. Its second field authenticates the manifest against accidental
corruption using SHA-256. Keep metadata and older versions intact. Use the
exact exported filenames for any local edits. Sync never sends edits back
to Palm.

| Report | Effect on the next host version |
| --- | --- |
| Equal | Keep matching content and record agreement. |
| Local | Keep the local addition, edit or removal and retain the previous common baseline. |
| Add | Include the new Palm database. |
| Overwrite | Replace a locally unchanged database only with `--allow-overwrite`. |
| Delete | Omit a database missing on Palm only with `--allow-delete`. Older versions remain available. |
| Conflict | Keep both sides intact and block publication, even with both permissions. |

Review the whole preview. Permissions cover all matching operations for
one invocation. Combine them only when both are intended. Missing permission
or a conflict returns a nonzero status and blocks the entire batch. To
resolve a conflict, save both originals separately, reconcile the complete
database in a disposable copy and preview again. A no-op creates no version.

After interruption, stop other writers and preserve the directory. Inspect
CURRENT and check the SHA-256 of the selected `vN/manifest.json` and the
files against its `published` entries. Account for any intentional local
edits separately. A remaining LOCK, NEXT or extra version blocks reuse.
For recovery, copy CURRENT and versions 1 through N into a fresh directory
only after verifying them. If the pointer or contents are uncertain, restore
the known good backup into a fresh directory instead. Preview before applying
again. A completed pointer switch can survive an interrupted command.

## Build and test

From the repository root, run the same commands used by CI.

```sh
cargo build --verbose
cargo test --verbose
```

For Direct Serial regression testing, use CloudpilotEmu on Debian WSL2 with a Linux PTY. For handheld testing, run the Linux build in Debian WSL2 and bridge its PTY to the Windows host's physical serial port. The `/dev/pts/1` example above stands for the PTY assigned by that bridge. On Windows, use a SerialLoom virtual COM pair for CloudpilotEmu. See the [Palm OS testing guide](tools/palm-os/README.md#direct-serial-hotsync-驗證) for the test setup.
