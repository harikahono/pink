# Spec Delta

## Purpose

Defines the OS-specific edges of the Pink server - where config and token live, how
desktop notifications and folder/URL opening work, and how the UI language is chosen -
so the same server binary runs on Linux, macOS, and Windows.

## ADDED Requirements

### Requirement: Config and token location follows the platform
The token SHALL live in the platform user config directory under `pink/token` (mode
`0600` on Unix): Linux `~/.config/pink/token` (honouring `XDG_CONFIG_HOME`), macOS
`~/Library/Application Support/pink/token`, Windows `%APPDATA%\pink\token`.

#### Scenario: Linux path unchanged
- **WHEN** the server starts on Linux with `XDG_CONFIG_HOME` unset
- **THEN** the token is read from or written to `~/.config/pink/token`

#### Scenario: macOS config path
- **WHEN** the server starts on macOS
- **THEN** the token is read from or written to `~/Library/Application Support/pink/token`

#### Scenario: Windows config path
- **WHEN** the server starts on Windows
- **THEN** the token is read from or written to `%APPDATA%\pink\token`

### Requirement: Drops folder is the same on every OS
Uploads SHALL be stored under the user's home directory in `~/Drops/YYYY-MM-DD/` on
Linux, macOS, and Windows.

#### Scenario: Upload lands in home Drops on macOS and Windows
- **WHEN** a user uploads a file on macOS or Windows
- **THEN** it is stored in the user's home directory under `Drops/<local date>/`

### Requirement: Arrival notification uses the native notification system
After a successful upload batch the server SHALL show one native desktop notification
for the batch: D-Bus notification on Linux, Notification Center on macOS, and a WinRT
toast on Windows identified as Pink (app id `io.github.harikahono.Pink`). If the
notification system is unavailable or fails, the upload SHALL still succeed.

#### Scenario: Notification shown once per batch
- **WHEN** an authenticated client uploads three files in one request on any supported OS
- **THEN** the operating system shows one Pink notification for that batch

#### Scenario: Unavailable notification system is ignored
- **WHEN** the notification system is unavailable or fails
- **THEN** the files are stored and the upload response is `201`

### Requirement: Notification click opens the day folder
Activating the default action of the arrival notification SHALL open the batch's day
folder in the system file manager on Linux, macOS, and Windows.

#### Scenario: Clicking the notification opens the day folder
- **WHEN** the user activates the arrival notification
- **THEN** the system file manager opens `~/Drops/YYYY-MM-DD` for that batch's local date

### Requirement: Opening folders and URLs uses the system default handler
The server SHALL open folders and URLs through the operating system's default handler
(file manager for folders, default browser for URLs) on Linux, macOS, and Windows.

#### Scenario: Open folder on each OS
- **WHEN** the server opens the drops folder on Linux, macOS, or Windows
- **THEN** the system file manager opens it without any Pink-specific configuration

### Requirement: Language follows the system locale
The UI language SHALL be Indonesian when the system locale is `id*` and English
otherwise, using the platform locale API on Linux, macOS, and Windows.

#### Scenario: Indonesian system locale on Windows
- **WHEN** the system locale on Windows is `id-ID`
- **THEN** the UI text is shown in Indonesian