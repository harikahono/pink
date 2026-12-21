# Spec Delta

## MODIFIED Requirements

### Requirement: Token bootstrap grants an authenticated session
The server SHALL persist a random 128-bit or stronger token in the platform config
directory under `pink/token` (mode `0600` on Unix, creating it on first start): Linux
`~/.config/pink/token`, macOS `~/Library/Application Support/pink/token`, Windows
`%APPDATA%\pink\token`. A request to `GET /?t=<token>` with the correct token SHALL set
an `HttpOnly; SameSite=Lax` cookie and redirect to `/`. A wrong or missing token SHALL
NOT set a cookie.

#### Scenario: First start creates token
- **WHEN** the server starts and the token file does not exist
- **THEN** it generates a random token, writes it with mode `0600` on Unix, and reuses that token on later starts

#### Scenario: Valid token sets cookie
- **WHEN** a client opens `/?t=<correct-token>`
- **THEN** the server responds with a redirect to `/` and a `Set-Cookie` header that is `HttpOnly` and `SameSite=Lax`

#### Scenario: Invalid token rejected
- **WHEN** a client opens `/?t=<wrong-token>`
- **THEN** the server responds with an error status and sets no cookie

### Requirement: Batch arrival triggers a best-effort notification
After a successful upload batch, the server SHALL show one native desktop notification
for the batch with a default action that opens the day folder. If the notification
system is unavailable or fails, the upload SHALL still succeed and no error SHALL be
returned to the client.

#### Scenario: Notification shown once per batch
- **WHEN** an authenticated client uploads three files in one request
- **THEN** the operating system shows one Pink notification for that batch and the upload response is unaffected

#### Scenario: Missing notify-send is ignored
- **WHEN** the notification system is unavailable and a batch upload succeeds
- **THEN** the files are stored and the response is `201`

#### Scenario: Missing notification system is ignored
- **WHEN** the notification system is unavailable and a batch upload succeeds
- **THEN** the files are stored and the response is `201`

#### Scenario: Clicking the notification opens the day folder
- **WHEN** the user activates the default action of the arrival notification
- **THEN** the server opens `~/Drops/YYYY-MM-DD` for that batch's local date