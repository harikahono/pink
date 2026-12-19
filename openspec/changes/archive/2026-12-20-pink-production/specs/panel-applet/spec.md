# Spec Delta

## REMOVED Requirements

### Requirement: Applet owns the server lifecycle
**Reason**: Kepemilikan server pindah ke capability `server-lifecycle` (systemd user
service). Applet tidak lagi spawn, restart, atau mematikan server - statusnya cuma
diprobe.
**Migration**: Install (script atau `just install`) memasang dan enable `pink.service`;
server hidup saat login dan restart sendiri kalau crash. Applet cukup dipasang ke panel
seperti sebelumnya.

## ADDED Requirements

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

## MODIFIED Requirements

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