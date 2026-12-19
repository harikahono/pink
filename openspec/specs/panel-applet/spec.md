# panel-applet Specification

## Purpose

Defines the COSMIC panel applet that observes the Pink server, shows one-click access to the phone QR code, the server status, and the drops folder, and never owns the server lifecycle.

## Requirements

### Requirement: Applet installs and appears in the COSMIC panel
The applet SHALL install as a user-level COSMIC panel applet with app ID `io.github.harikahono.Pink`, a desktop entry marked `X-CosmicApplet=true` and `NoDisplay=true`, and a monochrome symbolic icon, so it can be added from COSMIC Settings, Desktop, Panel, Configure applet.

#### Scenario: Applet offered by panel settings
- **WHEN** the user installs Pink and opens COSMIC Settings, Desktop, Panel, Configure applet
- **THEN** Pink is listed as an available applet and can be added to the panel

#### Scenario: Applet icon renders in panel
- **WHEN** the applet is added to the panel
- **THEN** the panel shows the symbolic Pink icon tinted to the current COSMIC theme

### Requirement: Applet reflects server state
The applet SHALL NOT launch or own the `pink` server; the server lifecycle belongs to
the user service defined in `server-lifecycle`. The applet SHALL read the token from
`~/.config/pink/token`, probe the server at `http://127.0.0.1:7465/` to determine its
status, and SHALL NOT offer a start or stop server control.

#### Scenario: Removing the applet keeps the server running
- **WHEN** the applet is removed from the panel while the user service is enabled
- **THEN** the `pink` server keeps running on port `7465`

#### Scenario: Applet starts no server
- **WHEN** the panel launches the applet
- **THEN** the applet spawns no `pink` process; it only reads the token file and probes the server

#### Scenario: Service not enabled is not hidden
- **WHEN** the panel launches the applet and nothing answers the probe
- **THEN** the applet shows its error state and the popup explains that the server is not running

### Requirement: Panel icon shows server state
The applet SHALL show a normal icon while the probe to `http://127.0.0.1:7465/`
succeeds and a distinct error state when the server is unreachable, such as the user
service not being enabled or port `7465` held by a non-Pink process. The error state
SHALL NOT be silent.

#### Scenario: Failed start is visible
- **WHEN** the server is unreachable because the user service is not enabled or port `7465` is held by another process
- **THEN** the panel icon changes to the error state and the popup shows a message that the server is not running

#### Scenario: Running service shows the normal icon
- **WHEN** the Pink user service is running and the probe to `http://127.0.0.1:7465/` succeeds
- **THEN** the panel shows the normal Pink icon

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
