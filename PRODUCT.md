# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

delegated: plain embedded HTML/CSS/JS served by the `pink` axum binary (confirmed in openspec/changes/pink-mvp/design.md; no frontend build step, single page)

## Users

One person moving files between their own Android phone and their own Pop!_OS laptop on the same home WiFi or phone hotspot. The phone is the primary shooter of screenshots; the laptop is the destination and the place where files are browsed.

## Product Purpose

Send a file or screenshot from phone to laptop (and back) without messaging yourself on WhatsApp: open the page from the phone home screen, pick files, they land in `~/Drops/<date>/` and announce themselves on the laptop. Success is a screenshot on the laptop in a few taps with no account and no internet round-trip.

## Positioning

Local-network only, no account, no cloud, single self-contained Rust binary plus a COSMIC panel applet that shows the QR code and owns the server. Nothing to configure.

## Operating Context

Phone browser (Chrome on Android) and laptop browser; server bound to port 7465 on the laptop's active LAN address; session starts when the Pink applet is in the COSMIC panel. Files live in `~/Drops/YYYY-MM-DD/` and are also managed with the laptop file manager.

## Capabilities and Constraints

Upload multiple files at once (drag/drop on laptop, picker on phone), 50 MB per request; browse files grouped by date with image thumbnails and download links; arrivals trigger a desktop notification that opens the day folder. Access is protected by a per-install token delivered through the applet's QR code. No delete, rename, preview modal, search, or auth account. Language (Indonesian/English) and light/dark theme follow the device.

## Brand Commitments

Name Pink (Ping + Punk). Logo `assets/pink-logo.jpeg`: pink creature head with crown-like spikes and a paper-plane ear on a dark ground; pink sampled ~`#FD2681`, brand accent `#FE2A85`.

## Evidence on Hand

`assets/` holds icon derivatives of `/home/harikahono/Downloads/pink_logo.jpeg`; `README.md` holds the original brief; `openspec/changes/pink-mvp/` holds the confirmed specs and design.

## Product Principles

- Fewest taps on the phone; zero typing of addresses or tokens.
- Files stay plain files on disk: no database, no hidden state.
- Local trust boundary is explicit: one token, cookie session, sanitized names, size limit.
- Follow the device for language, theme, and address choice.
- Do not add settings or controls the task does not need.
