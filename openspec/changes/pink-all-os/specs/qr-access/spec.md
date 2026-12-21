# Spec Delta

## Purpose

Defines how a user on any desktop OS shows the phone QR code and signs the phone in
without the COSMIC panel applet, through a loopback-only QR page opened by the `pink`
command.

## ADDED Requirements

### Requirement: Open command shows the QR page
The `pink open` command SHALL probe the local server and, when it is running, open
`http://127.0.0.1:7465/qr` in the system default browser.

#### Scenario: Open when the server is running
- **WHEN** the user runs `pink open` while the server is running
- **THEN** the system default browser opens the QR page

#### Scenario: Open when the server is down
- **WHEN** the user runs `pink open` and nothing is listening on port `7465`
- **THEN** the command exits with a non-zero status and a message naming the port

### Requirement: QR page is loopback-only
`GET /qr` SHALL render a page with a scannable QR code encoding
`http://<lan-ip>:7465/?t=<token>` only when the request arrives over the loopback
interface. Requests from non-loopback peers SHALL be rejected with `403` and SHALL NOT
contain the token or the QR.

#### Scenario: Loopback request renders the QR
- **WHEN** a local client requests `GET /qr` from `127.0.0.1`
- **THEN** the page shows a QR that scans to `http://<lan-ip>:7465/?t=<token>`

#### Scenario: LAN request is rejected
- **WHEN** a phone on the LAN requests `GET /qr`
- **THEN** the server responds `403` and the body contains no token or QR code

### Requirement: QR page follows language and theme
The QR page SHALL follow the request's `Accept-Language` header (Indonesian for
`id*`, otherwise English) and the browser's color scheme (light or dark), using
`#FE2A85` as the accent color, and SHALL tell the user to scan the code with their
phone.

#### Scenario: Dark Indonesian browser
- **WHEN** the request sends `Accept-Language: id` and the browser reports a dark color scheme
- **THEN** the page text is Indonesian and rendered in the dark palette with `#FE2A85` accents

#### Scenario: English fallback
- **WHEN** the request sends `Accept-Language: en-US` or no language header
- **THEN** the page text is English and the QR code is still rendered