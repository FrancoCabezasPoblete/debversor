# debversor

`debversor` is a small Rust CLI utility to parse versions from packages for debian. Specially usefull to set pin versions in Dockerfiless :whale:

It parses the `Packages.gz` index for a Debian distribution and architecture.

## Features

- Query one or more Debian package versions from the command line
- Read package names from a text file
- Choose Debian distribution and architecture
- Stream and decompress the package index without storing the whole file on disk

## Requirements

- Network access at runtime

## Build

```bash
cargo build --release
```

Run the binary from Cargo:

```bash
cargo run -- curl git
```

Or use the compiled executable:

```bash
./target/release/debversor curl git
```

## Usage

```text
debversor [--distro <name>] [--arch <name>] [--file <path>] <package>...
```

### Defaults

- `--distro`: `bullseye`
- `--arch`: `amd64`

### Examples

Query packages directly:

```bash
cargo run -- openssl libc6
```

Query a different Debian release and architecture:

```bash
cargo run -- --distro bookworm --arch arm64 openssl libc6
```

Read packages from a file:

```bash
cargo run -- --file packages.txt
```

Example `packages.txt`:

```text
# one package per line
openssl
libc6
curl
```

Example output:

```text
Fetching package index for bullseye (amd64)...
openssl: <version>
libc6: <version>
curl: <version>
```

If a package is not present in the selected index, the it prints:

```text
<package>: not found
```

## Notes

- The tool currently reads from Debian's `main` repository package index.
- When `--file` is used, package names are loaded from that file.
- Empty lines and lines starting with `#` in the file are ignored.
