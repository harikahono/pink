# Spec Delta

## MODIFIED Requirements

### Requirement: Release artifacts per architecture
A tagged release SHALL provide prebuilt `pink` binaries for Linux x86-64, Linux arm64,
and Windows x64 (macOS arm64 and x86-64 deferred), plus `pink-applet` for Linux
x86-64 and arm64 only, and a checksum file covering every attached file.

#### Scenario: arm64 user gets a native binary
- **WHEN** a user on an aarch64 Linux machine downloads the newest release
- **THEN** the arm64 `pink` binary runs on that machine without any build step

#### Scenario: macOS user gets a native binary (deferred)
- **WHEN** a user on an Apple Silicon Mac downloads the newest release
- **THEN** the macOS arm64 `pink` binary runs on that machine without any build step
- **NOTE** deferred; the macOS job is added in a later change

#### Scenario: Windows user gets a native binary
- **WHEN** a user on a Windows x64 machine downloads the newest release
- **THEN** `pink.exe` runs on that machine without any build step

#### Scenario: Checksums cover every artifact
- **WHEN** a release is published
- **THEN** the checksum file lists a hash for each attached binary

### Requirement: Install without a Rust toolchain
Install scripts SHALL install Pink without rustc, cargo, or build dependencies:
`install.sh` on Linux (binaries, systemd unit, applet files) and `install.ps1` on
Windows (binary, PATH entry, Start Menu shortcut running `pink open` with
AppUserModelID, logon task). Each enables the user service and starts the server.
The `install.sh` macOS branch is deferred with the macOS tasks.

#### Scenario: Fresh machine installs in one command
- **GIVEN** a fresh Linux machine with no Rust toolchain installed
- **WHEN** the user runs the install script
- **THEN** the Pink server is running on port `7465` and the applet files are installed for the COSMIC panel

#### Scenario: Fresh Linux machine installs in one command
- **GIVEN** a fresh Linux machine with no Rust toolchain installed
- **WHEN** the user runs the install script
- **THEN** the Pink server is running on port `7465` and the applet files are installed for the COSMIC panel

#### Scenario: Fresh macOS machine installs in one command (deferred)
- **GIVEN** a fresh macOS machine with no Rust toolchain installed
- **WHEN** the user runs `install.sh`
- **THEN** the Pink server is running on port `7465` and the LaunchAgent is loaded
- **NOTE** deferred; handled in a later change

#### Scenario: Fresh Windows machine installs in one command
- **GIVEN** a fresh Windows machine with no Rust toolchain installed
- **WHEN** the user runs `install.ps1`
- **THEN** the Pink server is running on port `7465`, `pink` is on the user PATH, the Start Menu shortcut opens the QR page, and the logon task is registered

#### Scenario: Unsupported architecture is rejected
- **WHEN** the install script runs on an architecture other than x86-64 or arm64
- **THEN** it exits with an error naming the supported architectures and installs nothing

### Requirement: Uninstall removes installed files but keeps data
The uninstall path SHALL remove the installed binaries, service definition, and
shortcuts/icons, stop the service, and SHALL leave `~/Drops` and the token file
untouched on every OS.

#### Scenario: Uninstall keeps drops and token
- **WHEN** the user uninstalls Pink after uploading files
- **THEN** the service and binaries are gone and `~/Drops` still contains the uploaded files

### Requirement: Source install performs the same steps
The `just install` recipe SHALL build from source and perform the same installation
steps as the release script: binaries, systemd unit, enable, desktop entry, and icons.

#### Scenario: Developer installs from source
- **WHEN** a developer with rustup runs `just install`
- **THEN** the installed service, unit, and applet files match what the release script installs