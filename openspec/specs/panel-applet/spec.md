# panel-applet Specification

## Purpose

Defines the COSMIC panel applet that owns the Pink server for the login session and gives one-click access to the phone QR code, the server URL, and the drops folder.

## Requirements

### Requirement: Applet installs and appears in the COSMIC panel
The applet SHALL install as a user-level COSMIC panel applet with app ID `io.github.harikahono.Pink`, a desktop entry marked `X-CosmicApplet=true` and `NoDisplay=true`, and a monochrome symbolic icon, so it can be added from COSMIC Settings, Desktop, Panel, Configure applet.

#### Scenario: Applet offered by panel settings
- **WHEN** the user installs Pink and opens COSMIC Settings, Desktop, Panel, Configure applet
- **THEN** Pink is listed as an available applet and can be added to the panel

#### Scenario: Applet icon renders in panel
- **WHEN** the applet is added to the panel
- **THEN** the panel shows the symbolic Pink icon tinted to the current COSMIC theme

### Requirement: Applet owns the server lifecycle
The applet SHALL launch the `pink` server binary as a child process when the applet starts and SHALL ensure the server terminates when the applet process ends. The server SHALL run for the login session without a systemd unit, and the applet SHALL restart it only if it exits unexpectedly while the applet is still running.

#### Scenario: Server starts with applet
- **WHEN** the panel launches the applet after login
- **THEN** a `pink` server process is running on port `7465`

#### Scenario: Server dies with applet
- **WHEN** the applet process exits or is removed from the panel
- **THEN** the `pink` server process terminates and port `7465` is released

#### Scenario: Crashed server is restarted
- **WHEN** the server exits unexpectedly while the applet is still running
- **THEN** the applet starts a new server process

### Requirement: Panel icon shows server state
The applet SHALL show a normal icon while the server is running and a distinct state when the server failed to start or exited repeatedly, such as when port `7465` is in use. The error state SHALL NOT be silent.

#### Scenario: Failed start is visible
- **WHEN** the server cannot start because port `7465` is already in use
- **THEN** the panel icon changes to an error state and the popup shows a message that port `7465` is in use

### Requirement: Popup shows QR from the active address
Opening the applet popup SHALL display a scannable QR code encoding `http://<ip>:7465/?t=<token>`, where `<ip>` is the non-loopback IPv4 address of the interface used for the default route and `<token>` is read from `~/.config/pink/token`. The applet SHALL select this address automatically and SHALL NOT ask the user to choose an interface. The popup SHALL NOT print the URL or token as text.

#### Scenario: QR encodes current address and token
- **WHEN** the laptop's default route uses `192.168.1.42` and the token file contains `abc123`
- **THEN** the popup shows a QR code that scans to `http://192.168.1.42:7465/?t=abc123`

#### Scenario: Address follows network change
- **WHEN** the laptop switches networks so the default route address changes and the user opens the popup again
- **THEN** the QR code encodes the new address

### Requirement: Popup provides two actions
The popup SHALL provide buttons to open the Pink web UI in the system default browser and to open `~/Drops` in the file manager. The default browser SHALL be resolved through the system's XDG default handler rather than a hardcoded browser. The popup SHALL NOT include a copy-URL control or a start or stop server control.

#### Scenario: Open web UI
- **WHEN** the user activates Open in browser
- **THEN** the system's default web browser opens the bootstrap URL

#### Scenario: Open drops folder
- **WHEN** the user activates Open ~/Drops
- **THEN** the file manager opens `~/Drops`

### Requirement: Applet language follows the device locale
Applet popup labels SHALL be Indonesian when the session locale is `id*` and English otherwise, matching the web UI's language choice.

#### Scenario: Indonesian locale
- **WHEN** the session locale is `id_ID.UTF-8`
- **THEN** popup labels are shown in Indonesian
