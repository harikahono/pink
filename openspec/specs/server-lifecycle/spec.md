# server-lifecycle Specification

## Purpose

Defines how the Pink server stays alive independent of the panel applet and desktop
shell: a user-level service that starts at login, restarts after crashes, reports
port conflicts, and exposes a presence any local client can probe.

## Requirements

### Requirement: Server starts at login as a user service
When the Pink user service is enabled, the `pink` server SHALL start automatically on
user login without a panel applet or a COSMIC session, and SHALL listen on port `7465`
for the duration of the session.

#### Scenario: Server runs without the applet
- **WHEN** a user logs into a Linux desktop session without the Pink applet in the panel and the Pink user service is enabled
- **THEN** a `pink` server process is listening on port `7465`

#### Scenario: Enabling the service starts it immediately
- **WHEN** the user enables and starts the Pink user service
- **THEN** the server is reachable on port `7465` without a reboot

### Requirement: Server restarts after unexpected exit
The service SHALL start a new `pink` server process after the server exits unexpectedly,
without user action.

#### Scenario: Crashed server comes back
- **WHEN** the `pink` server process exits with an error while the service is enabled
- **THEN** a new `pink` server process is running again on port `7465`

### Requirement: Port conflict is visible in the journal
If port `7465` is held by another process, the server SHALL exit with an error naming
the port conflict and the service SHALL keep that failure recorded in the user journal
instead of switching ports or failing silently.

#### Scenario: Port held by another process
- **WHEN** another process listens on port `7465` and the Pink user service starts
- **THEN** the user journal records the port-in-use failure and no `pink` server is running

### Requirement: Server presence is probeable
While running, the server SHALL answer `GET http://127.0.0.1:7465/` so any local
client can determine up or down state by probing.

#### Scenario: Probe succeeds while running
- **WHEN** the service is running and a client requests `http://127.0.0.1:7465/`
- **THEN** the client receives the Pink root page with status `200`

#### Scenario: Probe fails while stopped
- **WHEN** the service is stopped or has not started and nothing else listens on `7465`
- **THEN** the probe connection is refused
