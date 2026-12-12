# pilot-link-rs
A HotSync toolset for Palm OS PDA written with Rust.

## List RAM databases over Direct Serial

Connect the handheld's serial cradle or cable and free the port if another HotSync manager is using it. Run the command with the actual serial port name:

```sh
cargo run --bin pilot-link -- list --port COM8 --max-baud 9600
cargo run --bin pilot-link -- list --port /dev/ttyS0
```

When the command is waiting, open HotSync on the handheld, select **Local → Direct Serial**, and tap the HotSync button. A successful sync prints the ROM and available DLP versions, the database names, types and creators, and a count of the RAM databases on card 0. Bytes outside printable ASCII appear as `\xNN`. The command prints the inventory after the handheld confirms the end of the sync.

Use `--timeout-secs <seconds>` to change the timeout for the handshake and each DLP command from 30 seconds. Use `--max-baud <rate>` to cap the negotiated speed. The handshake starts at 9600 baud and the default upper limit is 115200 baud. Device and transport errors are reported on stderr with exit code 1. Invalid command-line arguments exit with code 2.

## Build and test

From the repository root, run the same commands used by CI.

```sh
cargo build --verbose
cargo test --verbose
```
