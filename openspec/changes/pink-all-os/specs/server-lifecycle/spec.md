# Spec Delta

## MODIFIED Requirements

### Requirement: Server starts at login as a user service
When the Pink user service is enabled, the `pink` server SHALL start automatically on
user login and listen on port `7465` for the session, without a panel applet or a
COSMIC session. The service is a systemd user unit on Linux, a logon Task Scheduler
task on Windows, and a LaunchAgent on macOS (deferred). The Windows task SHALL start
`pink.exe` without showing a console window.

#### Scenario: Server runs without the applet
- **WHEN** a user logs into a Linux desktop session without the Pink applet in the panel and the Pink user service is enabled
- **THEN** a `pink` server process is listening on port `7465`

#### Scenario: Enabling the service starts it immediately
- **WHEN** the user enables and starts the Pink user service
- **THEN** the server is reachable on port `7465` without a reboot

#### Scenario: macOS login autostart (deferred)
- **WHEN** the user logs into a macOS session with the Pink LaunchAgent installed
- **THEN** a `pink` server process is running and listening on port `7465`
- **NOTE** deferred; handled in a later change

#### Scenario: Windows logon autostart
- **WHEN** the user logs into Windows with the Pink scheduled task registered
- **THEN** a `pink` server process is running in the user's session and listening on port `7465` with no console window shown

### Requirement: Server restarts after unexpected exit
The service SHALL start a new `pink` server process after the server exits unexpectedly,
without user action, on Linux, macOS, and Windows.

#### Scenario: Crashed server comes back
- **WHEN** the `pink` server process exits with an error while the service is enabled
- **THEN** a new `pink` server process is running again on port `7465`

#### Scenario: Windows crash recovery
- **WHEN** the `pink` process exits with an error while the Windows logon task is registered
- **THEN** a new `pink` process is running again within two minutes without user action

### Requirement: Port conflict is visible in the journal
If port `7465` is held by another process, the server SHALL exit with an error naming
the port conflict and the service SHALL keep that failure recorded where the user can
read it (systemd user journal on Linux, a log file on macOS and Windows) instead of
switching ports or failing silently.

#### Scenario: Port held by another process
- **WHEN** another process listens on port `7465` and the Pink user service starts
- **THEN** the user journal records the port-in-use failure and no `pink` server is running

#### Scenario: Port conflict logged on macOS and Windows
- **WHEN** another process listens on port `7465` and the Pink service starts on macOS or Windows
- **THEN** the port-in-use failure is written to the Pink log file and no `pink` server is running
- **NOTE** Windows log path `%LOCALAPPDATA%\Pink\pink.log`, written by the binary itself;
  the macOS log path (`~/Library/Logs/pink.log`) is deferred with the macOS tasks