# pilot-link-rs
A HotSync toolset for Palm OS PDA written with Rust.

For local regression tests and agent handoff, see the [testing guide](tools/README.md).

## List RAM databases over Direct Serial

Connect the handheld's serial cradle or cable and free the port if another HotSync manager is using it. Run the command with the actual serial port name:

```sh
cargo run --bin pilot-link -- list --port COM8 --max-baud 9600
cargo run --bin pilot-link -- list --port /dev/pts/1 --max-baud 9600
```

When the command is waiting, open HotSync on the handheld, select **Local → Direct Serial**, and tap the HotSync button. A successful sync prints the ROM and available DLP versions, the database names, types and creators, and a count of the RAM databases on card 0. Bytes outside printable ASCII appear as `\xNN`. The command prints the inventory after the handheld confirms the end of the sync.

Use `--timeout-secs <seconds>` to change the timeout for the handshake and each DLP command from 30 seconds. Use `--max-baud <rate>` to cap the negotiated speed. The handshake starts at 9600 baud and the default upper limit is 115200 baud. Device and transport errors are reported on stderr with exit code 1. Invalid command-line arguments exit with code 2.

## Check internal Palm storage

Run the release binary, then start HotSync on the Palm. Replace the sample port
with your own. Each invocation uses one connection.

```sh
# Windows
.\target\release\pilot-link.exe df --port COM7 --timeout-secs 30
# Linux
./target/release/pilot-link df --port /dev/ttyUSB0 --timeout-secs 30
```

`df` accepts Direct Serial (including `--max-baud`), `net:local-IPv4` and
`usb:`. Bluetooth is unsupported. See the transport sections below before
connecting. The [verification record](doc/task/m7-diagnostics.md) distinguishes
loopback tests from emulator coverage. USB is outside the df test matrix.

Each internal card gets its own number and byte counts. RAM used is RAM total
minus free RAM. The percentage rounds down (N/A for zero RAM). Combined usage
includes all ROM. Older DLP versions may include dynamic heap space in free RAM.
Free space alone cannot guarantee a successful install. For files on removable
cards use `list -D /` and `fetch -D`.

Unlike pilot-dlpsh's `df`, this command prints the returned card number instead
of a fixed Card0 label and omits duplicate KiB columns. It waits for a complete
reply and successful EndOfSync before printing. Exit 2 means invalid arguments.
Exit 1 indicates a connection, protocol or output error. Check stderr and
discard any partial output after a write failure.

## Browse and copy expansion card files

Use `list -D` (or `--vfsdir`) to discover volumes and browse one directory at a time. Use `fetch -D` to copy one file without converting it. These commands open card files read-only. Omitting `-D` selects RAM databases. Card access requires VFS over serial, USB or NetSync.

For a Palm m130, insert a write-protected test SD card, connect the RS-232 cable, and close other HotSync listeners. Replace `COM8` with the port on your system. Start a separate Direct Serial HotSync for **each** command after the CLI starts waiting. Use the volume and file names printed by the preceding commands. This example uses an unlabeled card in slot 1 and the M7 test files.

```sh
pilot-link list --port COM8 --max-baud 9600 -D /
pilot-link list --port COM8 --max-baud 9600 -D /card1
pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM
pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM/EMPTY
pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM/PAGES
pilot-link fetch --port COM8 --max-baud 9600 -D /card1/PALM --name ZERO.BIN --output ./zero-copy
pilot-link fetch --port COM8 --max-baud 9600 -D /card1/PALM --name SAMPLE.BIN --output ./sample-copy
pilot-link list --port COM8 --max-baud 9600 -D /card1/PALM
```

Use an absolute ASCII path and a unique volume label. An unlabeled volume appears as `card` followed by its slot number. Supply a single safe filename and a new, private output directory. A successful fetch exits 0 and removes `.incomplete`. After a failure, treat any marked directory as partial, let the device return to HotSync, and retry with a new directory. A missing card prints `No volumes`. An empty directory prints `Empty directory`.

The m130 (Palm OS 4.1.2) listed all 1,536 entries in PAGES and copied both files on Windows GNU and Debian WSL2 (PilotLinkM1). Both copies matched the original 0-byte and 131,073-byte files. For WSL2, a Windows relay forwarded the physical COM port at 9600 baud to a raw Linux PTY. Replace `COM8` with the PTY path assigned for that session, such as `/dev/pts/1`.

Both platforms reported an empty slot and rejected missing paths. Stopping the host during a transfer left a partial file and `.incomplete`. Keep the card inserted and the device powered until HotSync ends. On both platforms we cancelled the session on the Palm, reconnected and listed PALM again. The SD card's directory inventory and all 1,538 test files matched the pre-sync checks.

On Windows GNU, the Sony CLIÉ PEG-SJ30 (Palm OS 4.1) used native WinUSB with a write-protected 16 MB Memory Stick. During HotSync, check that USB device `054c:0066` uses WinUSB on the port you are using. In our test, another port on the same hub used a legacy driver and the CLI timed out. Start each command first, then press HotSync once when prompted. Substitute the names returned by your device.

```sh
pilot-link list --port usb: -D /
pilot-link list --port usb: -D /SmallCard
pilot-link list --port usb: -D /SmallCard/PALM
pilot-link list --port usb: -D /SmallCard/PALM/EMPTY
pilot-link list --port usb: -D /SmallCard/PALM/PAGES
pilot-link fetch --port usb: -D /SmallCard/PALM --name ZERO.BIN --output ./sj30-zero
pilot-link fetch --port usb: -D /SmallCard/PALM --name SAMPLE.BIN --output ./sj30-sample
pilot-link list --port usb: -D /SmallCard/PALM
```

The SJ30 listed all 1,536 entries, returned both files byte for byte and reproduced the seven-entry PALM listing after missing-path errors. The card matched the pre-sync checks. A failed fetch can leave a zero-byte file alongside `.incomplete`. Check the exit status and marker even when you expect an empty file.

On Windows GNU and Debian WSL2, the emulated Sony T615C (4.1) used `--port net:127.0.0.1` with a loopback proxy and `/M7CARD`. Both platforms listed the empty directory, copied both files byte for byte and reproduced the five-entry PALM listing on reconnect. On Windows we started the CloudpilotEmu proxy manually. The emulated HandEra 330 (3.5.2) reported unsupported VFS on both platforms. See the [M7 verification record](doc/task/m7-vfs.md) for current hardware coverage and limitations.

The original pilot-link 0.12.5 can truncate directory listings or crash on these test cases. On the T615C, Palm OS can read one entry ahead and reject its own continuation cursor. The m130 also rejected a continuation during the WSL2 test. If a continuation returns DLP error `0x0004`, the Rust client retries from the start with a larger buffer, checking previously listed names and types in order. It stops on a changed prefix, lack of progress or another rejected continuation at the 65,526-byte limit. Large directories can still fail. An error never indicates a complete listing.

## Read RAM databases over native USB

USB is experimental. A Palm TX running Palm OS 5.4.9 completed repeated inventories and single PDB and PRC exports on Windows with WinUSB and Debian under WSL2. A full TX backup failed on a resource larger than 65,535 bytes. Keep any output marked `.incomplete` separate from verified backups. See the [M6.1 test record](doc/task/m6.1-usb.md) for coverage and limitations.

Connect one handheld with a data-capable cradle or cable. Close any competing sync manager. Run one command and select local USB HotSync on the Palm, then press the sync button. Some handhelds only appear on the bus during HotSync. Run a new command and press the button again for each operation.

The TX can appear as a charging device before HotSync. Leave it on the same USB port while the CLI waits for the sync interface. If a previous attempt stalled, cancel HotSync, reconnect the cable and start a fresh command before pressing the button.

```sh
cargo run --bin pilot-link -- list --port usb: --timeout-secs 60
cargo run --bin pilot-link -- fetch --port usb: --name MemoDB --output ./usb-memo-01
cargo run --bin pilot-link -- backup --port usb: --output ./usb-backup-01
cargo run --bin pilot-link -- backup --port usb: --profile palm-desktop --output ./usb-compatible-01
```

Use an exact name from the list and a fresh, private directory for each export. Read-only access includes private records and the files are unencrypted. Only back up data you are authorized to read. USB rejects baud settings, device suffixes, install, restore and sync. It never falls back to a serial port or network listener.

### Palm Desktop backup selection

Use `--profile palm-desktop` only with USB `backup`. It approximates the ordinary Palm Desktop backup selection. It keeps the existing safety exclusions and skips entries with the database list misc bit `0x80`, read-only databases (flag `0x0002`), and databases without the backup flag (`0x0008`). The CLI reports each exclusion and the saved and skipped counts. An otherwise eligible `valt` database or an entry with both `0x1000` and `0x2000` set stops the export before any database is opened because the required special handling or desktop trust is unavailable.

The profile reads every selected database on each run. It does not run other conduits, compare old backups or update handheld backup dates. An unreadable or truncated selected database still fails the backup and leaves `.incomplete`. For example, the TX's observed `WiFiCoreLib` flags exclude it from this profile. Its large resource remains unsupported. Omit the option for the existing broader RAM backup. The profile leaves `list` and `fetch` unchanged.

- **Windows** — The [nusb backend](https://docs.rs/nusb/0.2.9/nusb/) uses WinUSB. Check Device Manager during HotSync for the driver bound to the handheld interface. A legacy Palm Desktop driver may own it. The CLI does not replace drivers. If a driver change is needed, stop and record the original driver, interface and rollback procedure first.
- **Linux** — Check that the device appears in `lsusb` while syncing and the current user has access to its USB device node. A program or kernel driver such as `visor` may own the interface. The CLI does not detach kernel drivers, change permissions or reset devices.
- **WSL2** — Follow the [Microsoft USB guide](https://learn.microsoft.com/en-us/windows/wsl/connect-usb) for prerequisites. With an approved usbipd-win setup, check `usbipd list` during HotSync, attach only the intended shared device to WSL, then confirm it appears in Linux before the handshake expires. Windows cannot use the same device concurrently. After testing, detach it and undo any temporary sharing. A WSL2 result only covers that forwarded path.

For the TX on WSL2, keep the distribution running. Identify the device with `usbipd list` and share only that device with `usbipd bind --busid <BUSID>` in an administrator terminal. Press HotSync, then promptly run `usbipd attach --wsl --busid <BUSID>` after the sync interface appears. Start the Linux command immediately. Attaching the charging interface can lose the connection when the TX switches modes. Repeat the attach step for each new session. After testing, detach any active connection with `usbipd detach --busid <BUSID>`, then run `usbipd unbind --busid <BUSID>` as administrator and verify that the device is no longer shared.

The candidate IDs are `0830:0003`, `0830:0061` and `054c:0144`. These IDs can be shared by several models. The CLI checks the active USB descriptors and the handheld's HotSync port table. Unknown IDs are ignored. For ambiguous devices, disconnect other handhelds and retry. On interface or endpoint errors, verify the driver, USB mode and model before retrying. The timeout covers discovery and negotiation together, then each DLP command separately. If unplugged, reconnect and start again with a new output directory. Treat directories containing `.incomplete` as partial and private.

## Read RAM databases over Bluetooth

Pair the Palm and computer in their Bluetooth settings. On Windows, use an enabled classic Bluetooth adapter and the Windows Bluetooth stack. In Device Manager, open the paired Palm's properties, select **Details → Device instance path**, and format the twelve hex digits after `DEV_` as six colon-separated pairs. On Linux, use an active BlueZ service with a powered classic Bluetooth adapter. `bluetoothctl devices Paired` lists paired addresses. Run the CLI as a user allowed to register a BlueZ profile on the system bus. Linux Bluetooth hardware interoperability is unverified.

Run one command with the Palm's address. Once it is waiting, open HotSync on the handheld, choose **Local**, select your Bluetooth connection to this computer, and tap HotSync. Start a new command for each sync.

```sh
cargo run --bin pilot-link -- list --port bluetooth:00:11:22:33:44:55 --timeout-secs 60
cargo run --bin pilot-link -- fetch --port bt:00:11:22:33:44:55 --name MemoDB --output ./bt-memo-01
```

The CLI publishes the Palm HotSync service over RFCOMM channel 22 for one connection from the specified paired device. If another HotSync manager owns the channel, close that program and retry. After a cancellation or timeout, let the Palm return to its HotSync screen and start a fresh command. For `fetch`, choose a new, private output directory for each attempt. An interrupted export leaves `.incomplete` and may contain unencrypted private records. Bluetooth accepts `list` and `fetch` and rejects baud settings.

## Read RAM databases over Network HotSync

For `df`, `list`, `fetch` and `backup`, pass `net:` followed by the **local IPv4 address of the computer running the CLI**. Start the command first. The CLI accepts one connection on TCP 14238, prints the peer address on stderr, and exits after that operation. Start another command and tap HotSync again to reconnect.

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

`fetch` requires an exact, unique ASCII name (1–31 bytes). `backup` reads card 0 RAM, skipping Unsaved Preferences, system creators (`ppp_`, `u8EZ`, `PMHa`, `PMNe`, `Fnt1`, `modm`, `a68k`) and unsupported launchable PQA databases. It reports exclusions and counts. Both commands request read-only access **including private records**. Like pilot-link 0.12.5, RAM database exports skip records marked deleted or archived by the handheld. Active records in categories 8 through 15 are kept. This also applies to the Palm Desktop backup profile. Files are unencrypted. Protect incomplete directories just as carefully as successful backups.

Record databases produce PDB files and resource databases produce PRC files. Filename bytes outside ASCII letters, digits, spaces, hyphens and underscores use %HH escapes. The original database name stays in the header. Reserved names, case collisions and linked parent directories are rejected. The reader supports classic DLP items up to 65535 bytes and up to 64 MiB of data per database. It preserves Palm calendar fields without applying the host time zone.

Only use an output directory after a successful exit (0). Existing directories are never reused. A failed transfer exits with 1 and leaves a `.incomplete` marker alongside any partial data. Retry with a new directory. Keep other processes from changing the destination during transfer. Completion requires all file writes and a successful EndOfSync. This workflow does not install or restore data.

## Inspect a PDB or PRC offline

Build from the repository root with `cargo build --release --bin pilot-link`. Use
`./target/release/pilot-link.exe` in Windows PowerShell or `./target/release/pilot-link`
on Linux. For the HandEra example, start with an isolated emulator image containing
the M4 test databases. Substitute your serial endpoint for COM13 (for example,
`/dev/pts/1` on Linux). Start a new HotSync for each command when prompted.

```sh
./target/release/pilot-link list --port COM13
./target/release/pilot-link fetch --port COM13 --name M4Records --output ./records
./target/release/pilot-link fetch --port COM13 --name M4Resources --output ./resources
```

For the Sony and Tungsten network examples, follow the [emulator setup](tools/palm-os/README.md#network-hotsync)
and use `list --port net:127.0.0.1`, then `fetch --port net:127.0.0.1 --name NetworkDB --output ./network`.
Wait for HotSync to finish and disconnect. If you already have a backup, start here
with its actual filename.

```sh
./target/release/pilot-link file --header --list ./records/M4Records.pdb
./target/release/pilot-link file -H -l ./resources/M4Resources.prc
./target/release/pilot-link file -H -l ./network/NetworkDB.pdb
```

Select one or both views and supply one file. The header always prints first.
The command opens no device, creates no output files and prints no rows until
the entire database validates. Exit codes are 0 for success, 1 for I/O or
format errors and 2 for usage errors. Diagnostics go to stderr.

### Compatibility with pilot-link 0.12.5

| Original operation | Rust command | Fields compared in file order |
| --- | --- | --- |
| `pilot-file -H FILE` | `file --header FILE` or `file -H FILE` | Name, numeric flags, version, modification number, type, creator |
| `pilot-file -l FILE` | `file --list FILE` or `file -l FILE` | Entry count, zero-based index and byte length, then PDB attributes, category and UID or PRC type and ID |

Output is tab-separated. Flags, attributes and UIDs use hexadecimal. Non-printable
bytes use `\xNN` and backslashes are doubled. An empty list shows `entries` with
count 0 and the column headings. The header selects the index format regardless
of filename. The existing [reader](src/palm_file.rs) accepts classic single-index
files with at most 65,535 entries, 64 MiB of payload and 65,535 bytes per block.
Install and restore still check extensions. Dates, flag descriptions, other
`pilot-file` options, multiple inputs, content dumps, extraction and editing are
outside this release build's inspection support.

The [M7 results](doc/task/m7.md) cover Windows GNU and Debian 13.8 WSL2 on
HandEra 330 (3.5.2), Sony CLIÉ T615C (4.1) and Tungsten T (5.0).
Historical results for existing commands are separate from this inspection run.

| Existing commands | Earlier scope and evidence |
| --- | --- |
| `list` | [Read-only inventory](doc/task/m3-read-only-hotsync.md) |
| `fetch`, `backup` | [Database transfers](doc/task/m4-database-backup.md), [network](doc/task/m6-transport-devices.md), [USB limitations](doc/task/m6.1-usb.md), [Bluetooth](doc/task/m6.2-bluetooth.md) |
| `install`, `restore` | [Write workflows](doc/task/m5-install-restore-sync.md) |
| `sync` | [Incremental sync](doc/task/m5.1-incremental-sync.md) |

## Export Memo Pad notes offline

After fetching MemoDB or backing it up, disconnect and run either command
with the path to your copy. Both write the same mbox-style text to stdout.

```sh
./target/release/pilot-link memos --file ./records/MemoDB.pdb
./target/release/pilot-link memos -f ./records/MemoDB.pdb
```

Only classic MemoDB (DATA/memo) is supported. Like pilot-memos 0.12.5,
this keeps database order and prefixes each subject with the category.
A first line of 40 bytes or more gets `...` after byte 40 in the subject.
The body stays complete. Dates use UTC. This text format does not escape
mailbox separators. Deleted records are skipped. Unlike the original offline
command, this also skips private records. The backup can still contain them.

Category names and notes must use printable ASCII. Notes may also contain
tabs and LF. Invalid input fails before any output. A write failure can
leave partial output. Exit codes match `file`.

### Memo Pad compatibility with pilot-link 0.12.5

| Original | Rust release builds | Verified offline inputs |
| --- | --- | --- |
| `pilot-memos -f FILE` | `memos -f FILE` and `memos --file FILE` on Windows GNU and Debian 13.8 WSL2 | Synthetic classic MemoDB files and copies fetched from CloudpilotEmu 2.3.0 HandEra 330 (Palm OS 3.5.2) and Sony CLIÉ T615C (4.1) |

Both builds matched the original categories, subjects, bodies and order after
excluding private notes and normalizing timestamps and platform line endings.
On both platforms, we listed and fetched MemoDB over Direct Serial on the
HandEra and Network HotSync on the Sony. After disconnecting, both commands
exported the same four public notes from each copy. See the [test results](doc/task/m7-pim.md).

## Extract a JPEG from a Palm Foto backup

```sh
./target/release/pilot-link foto --convert trip.jpg.pdb --output "Trip photo.jpg"
```

Use `-c` for `--convert`. This offline command accepts one classic record
database with type and creator `Foto`. It joins DBLK payloads in record order
without re-encoding the JPEG. It checks block lengths (up to 4096 bytes),
the optional empty block after a full final block, and JPEG start and end
markers. It cannot detect all damage inside the image. Thumbnail databases,
Treo-specific formats and live transfers are outside this command's scope.

Unlike `pilot-foto -c` in 0.12.5, this command requires a new output path
and never uses the database name as a filename. Existing files are refused.
Exit codes are 0 for success, 1 for conversion or I/O errors and 2 for usage.

Windows GNU and Debian 13.8 WSL2 release builds produced byte-identical
copies of the original photos and the 0.12.5 output for three synthetic
backups (2048, 4096 and 5120 JPEG bytes). All six images decoded correctly.
See the [verification record](doc/task/m7-media.md).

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

## Command coverage for pilot-link 0.12.5

The table covers all 35 entries in `src/Makefile.am` under `bin_PROGRAMS`.
Use the Rust subcommands with `pilot-link`. Partial support covers only the
listed workflows. A dash means no corresponding Rust command or test evidence.
Conditional Perl scripts and library bindings are outside this inventory.

| Original program | Support and Rust workflow | Verification |
| --- | --- | --- |
| `pilot-dlpsh` | Partial. `df` only, no interactive shell | [Loopback and matrix status](doc/task/m7-diagnostics.md) |
| `pilot-file` | Partial. Offline `file -H -l` inspection | [File tests](doc/task/m7.md) |
| `pilot-foto` | Partial. Offline `foto -c` to a new JPEG | [Foto tests](doc/task/m7-media.md) |
| `pilot-memos` | Partial. Offline `memos -f` for classic MemoDB | [Memo tests](doc/task/m7-pim.md) |
| `pilot-xfer` | Partial. `list`, `fetch`, `backup`, new-only `install` and `restore`, one-way `sync`, read-only VFS | [Database workflows](#compatibility-with-pilot-link-0125), [VFS](doc/task/m7-vfs.md) |
| `pilot-addresses`, `pilot-clip`, `pilot-csd`, `pilot-debugsh`, `pilot-dedupe` | Unsupported | — |
| `pilot-getram`, `pilot-getrom`, `pilot-getromtoken`, `pilot-hinotes` | Unsupported | — |
| `pilot-install-datebook`, `pilot-install-expenses`, `pilot-install-hinote`, `pilot-install-memo`, `pilot-install-netsync`, `pilot-install-todo`, `pilot-install-todos`, `pilot-install-user` | Unsupported | — |
| `pilot-nredir`, `pilot-read-expenses`, `pilot-read-ical`, `pilot-read-notepad`, `pilot-read-palmpix`, `pilot-read-screenshot`, `pilot-read-todos`, `pilot-read-veo` | Unsupported | — |
| `pilot-reminders`, `pilot-schlep`, `pilot-foto-treo600`, `pilot-foto-treo650`, `pilot-wav` | Unsupported | — |

## Build and test

From the repository root, run the same commands used by CI.

```sh
cargo build --verbose
cargo test --verbose
```

For Direct Serial regression testing, use CloudpilotEmu on Debian WSL2 with a Linux PTY. For handheld testing, run the Linux build in Debian WSL2 and bridge its PTY to the Windows host's physical serial port. The `/dev/pts/1` example above stands for the PTY assigned by that bridge. On Windows, use a SerialLoom virtual COM pair for CloudpilotEmu. See the [Palm OS testing guide](tools/palm-os/README.md#direct-serial-hotsync-驗證) for the test setup.
