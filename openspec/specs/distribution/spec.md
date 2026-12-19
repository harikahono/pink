# distribution Specification

## Purpose

Defines how a person installs, updates, and removes Pink on a Linux machine without a
Rust toolchain, and what the published release artifacts contain.

## Requirements

### Requirement: Release artifacts per architecture
A tagged release SHALL provide prebuilt `pink` and `pink-applet` binaries for Linux
x86-64 and Linux arm64, plus a checksum file covering every attached binary.

#### Scenario: arm64 user gets a native binary
- **WHEN** a user on an aarch64 Linux machine downloads the newest release
- **THEN** the arm64 `pink` binary runs on that machine without any build step

#### Scenario: Checksums cover every artifact
- **WHEN** a release is published
- **THEN** the checksum file lists a hash for each attached binary

### Requirement: Install without a Rust toolchain
An install script SHALL download the binary matching the machine's architecture, place
`pink` and `pink-applet` in `~/.local/bin`, install the systemd unit, desktop entry,
and icons, and enable the user service - on a machine with no rustc, cargo, or build
dependencies.

#### Scenario: Fresh machine installs in one command
- **GIVEN** a fresh Linux machine with no Rust toolchain installed
- **WHEN** the user runs the install script
- **THEN** the Pink server is running on port `7465` and the applet files are installed for the COSMIC panel

#### Scenario: Unsupported architecture is rejected
- **WHEN** the install script runs on an architecture other than x86-64 or arm64
- **THEN** it exits with an error naming the supported architectures and installs nothing

### Requirement: Uninstall removes installed files but keeps data
The uninstall path SHALL remove the installed binaries, unit, desktop entry, and icons,
stop the service, and SHALL leave `~/Drops` and `~/.config/pink/token` untouched.

#### Scenario: Uninstall keeps drops and token
- **WHEN** the user uninstalls Pink after uploading files
- **THEN** the service and binaries are gone and `~/Drops` still contains the uploaded files

### Requirement: Source install performs the same steps
The `just install` recipe SHALL build from source and perform the same installation
steps as the release script: binaries, systemd unit, enable, desktop entry, and icons.

#### Scenario: Developer installs from source
- **WHEN** a developer with rustup runs `just install`
- **THEN** the installed service, unit, and applet files match what the release script installs
