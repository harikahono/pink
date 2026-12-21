# transfer-api Specification

## Purpose

Defines how the Pink server authenticates LAN clients, receives and stores uploaded files, and serves the embedded upload and file-list web UI.

## Requirements

### Requirement: Token bootstrap grants an authenticated session
The server SHALL persist a random 128-bit or stronger token in `~/.config/pink/token` with mode `0600`, creating it on first start. A request to `GET /?t=<token>` with the correct token SHALL set an `HttpOnly; SameSite=Lax` cookie and redirect to `/`. A wrong or missing token SHALL NOT set a cookie.

#### Scenario: First start creates token
- **WHEN** the server starts and `~/.config/pink/token` does not exist
- **THEN** it generates a random token, writes it with mode `0600`, and reuses that token on later starts

#### Scenario: Valid token sets cookie
- **WHEN** a client opens `/?t=<correct-token>`
- **THEN** the server responds with a redirect to `/` and a `Set-Cookie` header that is `HttpOnly` and `SameSite=Lax`

#### Scenario: Invalid token rejected
- **WHEN** a client opens `/?t=<wrong-token>`
- **THEN** the server responds with an error status and sets no cookie

### Requirement: All data routes require authentication
The server SHALL require a valid session cookie for `POST /upload`, `GET /api/files`, `GET /f/<date>/<name>`, and `DELETE /f/<date>/<name>`. Unauthenticated requests to data routes SHALL be rejected with `401` and SHALL NOT reveal file names or accept uploads. An unauthenticated `GET /` SHALL return only a minimal page instructing the user to scan the QR code.

#### Scenario: Unauthenticated list rejected
- **WHEN** a client without a valid cookie requests `GET /api/files`
- **THEN** the server responds `401` with no file data

#### Scenario: Unauthenticated upload rejected
- **WHEN** a client without a valid cookie sends `POST /upload`
- **THEN** the server responds `401` and writes no file

#### Scenario: Drive-by form cannot upload
- **WHEN** a web page on another origin submits a form to `POST /upload` in the user's browser without the cookie
- **THEN** the request is rejected with `401` and no file is stored

#### Scenario: Unauthenticated root page reveals nothing
- **WHEN** a client without a valid cookie requests `GET /`
- **THEN** the response contains only the scan-QR instruction and no file names or upload form

### Requirement: Batch upload stores files under date folders
An authenticated `POST /upload` SHALL accept one or more files in a multipart request up to 50 MB total, store each under `~/Drops/YYYY-MM-DD/` using the local server date, and return `201` with the stored names. Requests exceeding 50 MB SHALL be rejected without storing partial files.

#### Scenario: Multiple files in one request
- **WHEN** an authenticated client uploads three files totaling under 50 MB on 2026-12-19
- **THEN** all three files are stored in `~/Drops/2026-12-19/` and the response is `201` listing the stored names

#### Scenario: Oversized request rejected
- **WHEN** a request body exceeds 50 MB
- **THEN** the server rejects the request and stores no file from that request

### Requirement: Uploaded filenames are sanitized
The server SHALL derive each stored name from the client-supplied filename by taking its basename and removing path separators, `..` segments, and control characters. A name that is empty after sanitization SHALL be rejected with `400`.

#### Scenario: Path traversal stripped
- **WHEN** a client uploads a file named `../../.bashrc`
- **THEN** the file is stored inside the day folder under the sanitized name `.bashrc` and nothing is written outside `~/Drops`

#### Scenario: Empty name rejected
- **WHEN** a client uploads a file whose name is `..` or empty
- **THEN** the server responds `400` and stores nothing

### Requirement: Existing files are never overwritten
When a sanitized name already exists in the day folder, the server SHALL store the new file under `name (1).ext`, `name (2).ext`, and so on, preserving the extension. Existing files SHALL remain unchanged.

#### Scenario: Second upload of same name gets suffix
- **WHEN** `shot.png` already exists in the day folder and another `shot.png` is uploaded
- **THEN** the new file is stored as `shot (1).png` and the original `shot.png` is unchanged

#### Scenario: Third upload increments suffix
- **WHEN** `shot.png` and `shot (1).png` exist and another `shot.png` is uploaded
- **THEN** the new file is stored as `shot (2).png`

### Requirement: Uploads are written atomically
The server SHALL write each upload to a temporary dotfile in the destination folder and rename it into place only after the file is fully written. Partial or failed uploads SHALL NOT appear in the file listing.

#### Scenario: Failed upload leaves no visible file
- **WHEN** an upload is aborted mid-transfer
- **THEN** no complete file appears in `GET /api/files` and no leftover partial file is listed

### Requirement: File listing groups files by date
An authenticated `GET /api/files` SHALL return JSON listing files in `~/Drops`, grouped by date with the newest date first and newest file first within a date. Each entry SHALL include the file name, date, size, modification time, and a URL under `/f/` to retrieve it.

#### Scenario: Files grouped newest first
- **WHEN** files exist in `~/Drops/2026-12-18/` and `~/Drops/2026-12-19/`
- **THEN** `GET /api/files` returns the 2026-12-19 group before 2026-12-18 and includes name, date, size, mtime, and download URL for each file

#### Scenario: Hidden temporary files excluded
- **WHEN** the day folder contains a dotfile left by an interrupted upload
- **THEN** `GET /api/files` does not include it

### Requirement: Download route serves stored files only
`GET /f/<date>/<name>` SHALL require authentication and serve the file only when `<date>` is a valid date segment and `<name>` resolves to an existing regular file inside the matching `~/Drops/<date>/` folder. Any path separator, `..`, or name outside that folder SHALL be rejected with `400` or `404`.

#### Scenario: Valid file downloads
- **WHEN** an authenticated client requests `/f/2026-12-19/shot.png`
- **THEN** the server returns the file contents

#### Scenario: Traversal attempt rejected
- **WHEN** an authenticated client requests `/f/2026-12-19/..%2F..%2Fetc%2Fpasswd`
- **THEN** the server rejects the request and serves no file outside the day folder

### Requirement: Batch arrival triggers a best-effort notification
After a successful upload batch, the server SHALL invoke `notify-send` to show one notification for the batch, offering a default action that opens the day folder. If `notify-send` is missing or fails, the upload SHALL still succeed and no error SHALL be returned to the client.

#### Scenario: Notification shown once per batch
- **WHEN** an authenticated client uploads three files in one request
- **THEN** the server invokes `notify-send` once for that batch and the upload response is unaffected

#### Scenario: Missing notify-send is ignored
- **WHEN** `notify-send` is not installed and a batch upload succeeds
- **THEN** the files are stored and the response is `201`

#### Scenario: Clicking the notification opens the day folder
- **WHEN** the user activates the default action of the arrival notification
- **THEN** the server opens `~/Drops/YYYY-MM-DD` for that batch's local date

### Requirement: Server binds a fixed port with a clear error
The server SHALL listen on `0.0.0.0` port `7465`. If the port is already in use, the server SHALL exit with a non-zero status and an error message naming the port conflict rather than selecting another port.

#### Scenario: Port conflict reported
- **WHEN** another process is already listening on port `7465` and the server starts
- **THEN** it fails to start with an error stating that port `7465` is in use

### Requirement: Delete removes a stored copy
An authenticated `DELETE /f/<date>/<name>` SHALL remove that file from `~/Drops/<date>/` and respond `204`; a missing file SHALL be `404` and an invalid date or name `400`. When the day folder becomes empty, the server SHALL remove the folder. The delete action touches only the `~/Drops` copy; files elsewhere on the server's filesystem are unchanged.

#### Scenario: Delete a stored file
- **WHEN** an authenticated client deletes `shot.png` from `~/Drops/2026-12-19/`
- **THEN** the response is `204`, the file is gone from the listing, and an empty `2026-12-19` folder is removed

#### Scenario: Delete missing file
- **WHEN** an authenticated client deletes a name that does not exist
- **THEN** the server responds `404`

#### Scenario: Delete from the UI
- **WHEN** a user taps the delete action on a row in the web UI
- **THEN** the file disappears from the list after the request succeeds

### Requirement: Embedded web UI supports upload and browsing
The server SHALL serve an embedded single-page UI with a multi-file upload control that also accepts drag and drop, upload progress, and a file list grouped by date with image thumbnails, download links, and delete actions: per-file delete, ticked multi-select delete (with a select-all checkbox
per day folder) with a confirmation modal, and a global delete-all. The UI SHALL follow the browser's language (Indonesian for `id*`, otherwise English) and color scheme (light or dark), using `#FE2A85` as the accent color. The UI SHALL NOT offer rename or full-screen preview.

#### Scenario: Upload and see new file
- **WHEN** an authenticated user selects files in the UI and uploads them
- **THEN** progress is shown, the files appear in the dated list after success, and image files show a thumbnail

#### Scenario: Bulk delete with confirmation
- **WHEN** a user ticks two or more rows and confirms the delete modal
- **THEN** all ticked files are removed and the list refreshes

#### Scenario: Delete all in one day
- **WHEN** a user ticks the day's select-all checkbox and confirms the delete modal
- **THEN** every file of that date is removed and the empty day folder disappears

#### Scenario: Language and theme follow device
- **WHEN** the browser reports Indonesian and a dark color scheme
- **THEN** UI text is Indonesian and the page renders in the dark palette with `#FE2A85` accents
