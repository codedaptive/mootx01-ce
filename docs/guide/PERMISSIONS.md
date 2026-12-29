---
version: 0.1.2
created: 2026-07-23
date: 2026-10-13
---

# Permissions: What MOOTx01 Asks For and Why

MOOTx01 asks for a device permission only when you first use a feature that needs it. Nothing on this page is turned on at install. Our rule is simple: if a feature does not need access, it does not ask, and if you say no, everything else keeps working.

This page lists each permission, what we do with it, and what happens if you decline.

---

## Calendar access

**When you see it:** the first time you tap **Mine Now** with the Calendar miner turned on, or when you set a Calendar mining schedule in Settings.

**What MOOTx01 does with it:** reads the titles and start times of events in the next seven days and files them into your estate on your device. It does not read event notes, attendees, video-call links, or locations.

**Where the data goes:** into your local estate, and into your own iCloud account if you turned on iCloud Sync. It is never sent to Codedaptive.

**If you decline:** Calendar mining is skipped quietly. The rest of the app works normally.

**To change it later:** Settings → Privacy & Security → Calendars → MOOTx01.

---

## Contacts access

**When you see it:** the first time you tap **Mine Now** with the Contacts miner turned on, or when you set a Contacts mining schedule.

**What MOOTx01 does with it:** reads contact names and birthdays and files them into your estate on your device. It does not read email addresses, phone numbers, street addresses, notes, or photos.

**Where the data goes:** the same place as Calendar data. Your local estate, and your own iCloud account only if you turned on sync.

**If you decline:** Contacts mining is skipped quietly.

**To change it later:** Settings → Privacy & Security → Contacts → MOOTx01.

---

## Local network

**When you see it:** the first time the LAN server starts. That only happens if you turned the LAN server on in Settings → LAN Server.

**What MOOTx01 does with it:** lets the app listen on your local network so AI tools on the same Wi-Fi, such as Claude Code or Cursor, can read from your estate. Those tools can search and read. They cannot write, change, or delete anything. On iPhone and iPad the server runs only while the app is open.

**Where the data goes:** local network traffic stays on your home or office network and does not pass through any outside server.

**If you decline:** the LAN server cannot start. AI tools elsewhere on your network cannot reach the estate, but the app works normally on the device itself.

**To change it later:** Settings → Privacy & Security → Local Network → MOOTx01.

---

## Face ID, Touch ID, or passcode

**When you see it:** the first time you start the LAN server, if it is turned on in Settings → LAN Server.

**What MOOTx01 does with it:** confirms that you own the estate before the LAN server starts accepting connections. The app never stores your face or fingerprint. The operating system handles the check.

**If you decline:** the LAN server does not start. Everything else works normally.

**To change it later:** Settings → Privacy & Security → Face ID & Passcode.

---

## Siri and Shortcuts

**When you see it:** when you add a MOOTx01 shortcut in the Shortcuts app, or the first time you use a MOOTx01 phrase with Siri.

**What MOOTx01 does with it:** registers two voice phrases, so you can say things like "Capture this in MOOTx01" or "Search my memories in MOOTx01." Siri hands the request to the app, and the app handles it on your device.

**If you decline:** the Siri phrases for MOOTx01 do not work. The app still works normally.

**To change it later:** Settings → Siri & Search → MOOTx01.

---

## Ultra Wideband (Nearby Interaction)

**When you see it:** when you pair two estates by holding two iPhones close together.

**What MOOTx01 does with it:** uses Ultra Wideband distance sensing to confirm the two devices are physically next to each other before pairing starts. It replaces scanning a QR code. No location data is collected.

**If you decline:** proximity pairing is not available. You can still pair with a QR code or by manual entry.

**To change it later:** Settings → Privacy & Security → Nearby Interactions → MOOTx01.

---

## Summary

| Permission | When it is asked | Off by default? | If you decline |
|---|---|---|---|
| Calendar | First run of the Calendar miner | Yes | Calendar mining is skipped |
| Contacts | First run of the Contacts miner | Yes | Contacts mining is skipped |
| Local Network | Turning on the LAN server | Yes (the LAN server is off by default) | LAN server unavailable |
| Face ID, Touch ID, or passcode | Turning on the LAN server | Yes | LAN server unavailable |
| Siri & Shortcuts | First Siri use | Yes | Siri phrases unavailable |
| Nearby Interaction | Proximity pairing | Yes | Proximity pairing unavailable; QR still works |

For the full picture of what data leaves your device and when, see the [Privacy Policy](../../PRIVACY.md).

## Changelog

- 0.1.2 (2026-10-13): Changelog wording: process references removed. No contract change.
