---
title: "MOOTx01: User Guide"
version: v0.7.4
status: draft
date: 2026-10-14
---

# MOOTx01: User Guide

MOOTx01 is your personal memory on your Apple devices. You save things worth remembering, such as notes, links, and facts, and find them later by asking, searching, or letting an on-device assistant answer from them. Everything lives on your device, encrypted. Nothing goes to a server you do not control.

This guide covers what the app does and how to use each part of it. When a feature needs a one-time setup step, such as a permission or signing into iCloud, we point it out.

---

## The idea in one minute

- A **memory** is called a **Drawer**. It is a piece of text you filed, with a location and a privacy level.
- You **capture** memories and **recall** them. You can also move, edit, withdraw, or permanently erase them.
- Each memory has a **privacy level** (Normal, Elevated, Restricted, or Secret) and is either **private** (the default) or **public**. Only memories you mark *public* can reach Spotlight, a connected device, or the assistant. Everything else stays put.

---

## First launch: what to expect

The first time you open MOOTx01, a short guided walkthrough helps you save your first memory and find it again. It takes under a minute. You can tap **Skip** to go straight into the app.

Once you finish the walkthrough, it does not appear again.

---

## The app at a glance

MOOTx01 changes its navigation to fit the space it has. In a wide window (Mac, or iPad at full width) it uses a **sidebar**. In a narrow window (iPhone, or iPad in Split View) it uses a **tab bar** along the bottom. The destinations are the same either way, and switching between the two, for example by rotating an iPad, keeps you where you were.

**Everyday destinations.** These are all a new user needs:

- **Capture:** save a thought, note, or idea.
- **Recall:** search your memories.
- **Review:** the Review Center. It shows what your estate remembers now, what matters today, what changed, and what may be ready to retire.
- **Intelligence:** ask an on-device assistant that answers from your memories.

**Settings** is the **gear icon** in the toolbar. On a Mac you can also open it from the app menu with ⌘,. It holds the iCloud Sync switch, the Advanced Mode switch, and the Quick Capture button setting. Settings is no longer a tab.

**Advanced Mode** adds destinations for engineers and power users. Turn it on in **Settings → Advanced Mode**. In a wide window they appear in an *Advanced* section of the sidebar. In a narrow window they appear in an **Advanced** menu in the toolbar, and the everyday tab bar stays as it is:

- **Overview:** your most relevant and recent memories, as the estate's tools see them.
- **Apple Surfaces:** how MOOTx01 shows up in Siri, Spotlight, and Shortcuts.
- **Edges:** a status board of what is connected and what is not.
- **Engine:** how the app hosts your estate, plus the portable LAN server.
- **Federation:** share selected memories with another MOOTx01 estate on your local network, when you choose, for a limited time.
- **Miners:** optional automatic capture from Calendar and Contacts.

Advanced Mode stays on between launches. You can turn it off any time in **Settings**. If you turn it off while you are on an Advanced destination, the app takes you back to Capture.

**Attachment status.** A small indicator shows whether the app is connected to your estate: a colored dot plus the connection path. In a narrow window it sits in a compact pill just above the tab bar. Long paths are shortened in the middle, and VoiceOver reads the full path. In a wide window it runs along the bottom as a status band.

**Quick Capture.** A blue round button with a plus sign sits in the **lower-right corner** in every layout. See *Capturing a memory* below.

---

## Capturing a memory

**In the app:** open **Capture**, type your note, pick a location (a "room"), choose Private or Public, and save.

**By voice (Siri):** say **"Capture this in MOOTx01"** or **"Remember this with MOOTx01."**

**From any app (Share Sheet):** select text or a link, tap Share, and choose **MOOTx01**. The Share Sheet hands the content to MOOTx01, and it is filed the next time the app runs. That means sharing works even when the app is closed. Shared links are saved as the link itself.

**From the Action Button or Shortcuts:** add the "Capture Memory" shortcut and trigger it however you like.

**Quick Capture, from anywhere in the app:** a **blue round button with a plus sign** sits in the **lower-right corner**. It is in the same place on Mac, iPad, and iPhone, and it stays in the physical lower right even in right-to-left languages. Tap it, or press **⌘K** on a keyboard, to capture without losing your place:

- If you are already on **Capture**, the text field clears and the cursor goes back to it, ready for a new entry. There is no undo for that clear, so do not press it mid-draft if you want to keep what you wrote. Move to another destination first.
- If you are anywhere else, a **Quick Capture** sheet slides up. File your memory and tap **Done** or **Cancel**. You stay on the destination you were on.

**Hiding the Quick Capture button.** If you would rather keep the corner clear, open **Settings** (the gear icon) → **Quick Capture** and turn off **Quick Capture Button**. The button disappears. Navigation, status, and everything else stay where they are. **⌘K still works when the button is hidden,** because the shortcut belongs to the app, not the button.

![Quick Capture button in the lower-right corner on iPhone, above the tab bar and status pill](assets/quick-capture/quick-capture-iphone-visible.png)

![The same screen with Quick Capture turned off. The button is gone; navigation and status remain.](assets/quick-capture/quick-capture-iphone-hidden.png)

**Privacy at capture:** the Private or Public choice matters. Private is the default and never leaves the device. Public means the memory can appear in Spotlight, be served to clients on your other devices, and be used by the assistant. You can make a private memory public later by editing it.

---

## Recalling a memory

**In the app:** open **Recall** and search.

**By voice:** say **"Recall from MOOTx01"** or **"Search my memories in MOOTx01."**

**In Spotlight:** memories you marked *public* appear in system search on Apple silicon. Private, Restricted, and Secret memories never do.

**In a Shortcut:** the Recall action returns the actual memories. You can recall in one step and act on them in the next: open a link, share the text, or pass them to another action.

---

## Curating memories

- **Reanchor:** move a memory to a different location or room.
- **Mutate:** edit a memory, including changing it from private to public.
- **Withdraw:** retire a memory. Its history is kept, not destroyed.
- **Expunge:** permanently erase a memory. This is guarded. It always asks you to confirm, and it cannot be triggered from a URL or link.
  - A memory you have **accepted** cannot be erased this way. That stays true after it is contested, superseded or withdrawn. Accepted memories are your audit record, so no assistant, Shortcut or review action can delete one. The erase tells the assistant that only you, the estate owner, can remove it. Today the only way to do that is to remove the whole estate from the command line with `mootx01 db delete <name>`, which requires elevated permissions.
- **Batch actions:** edit or withdraw many memories at once, with a single **Undo** for the last batch withdrawal.

---

## The Review Center: ask what your MOOT remembers

As an estate grows, searching it is not enough. You also want to know what it holds now, what it surfaced today, and what has gone stale. That is what the **Review** tab is for.

Open **Review** and pick one of four reviews from the selector at the top:

- **Dashboard:** what your estate remembers now. Which rooms are getting attention, which memories hold everything together, and what currently conflicts.
- **Morning:** the context and open work that matter today. Yesterday's journal, a recall of recent work, and the findings still waiting on you.
- **End of Day:** what changed, what was decided, and what still needs attention.
- **Weekly:** memories that may be fading, contradicted, or ready to retire.

Each review builds the first time you open it, and the result is kept while you switch between them. **Refresh** rebuilds the one you are looking at. A review only reads your estate. Opening one never changes anything.

### Where every line comes from

Every row has a **Where this came from** disclosure. Open it to see the exact MOOT tool that produced the row, the arguments it was called with, and the raw line the row was read from. Nothing in a review is made-up prose. If a number is on screen, some part of MOOT computed it, and the row shows you which part.

Numbers appear exactly as MOOT reported them. A momentum or centrality score is a raw score, not a percentage.

### When a section is empty

An empty section always says why, in MOOT's own words: "0 result(s)", a refusal, or a note that nothing in the time window qualified. A blank area would leave you wondering whether the review ran at all.

One section says something more. Weekly's **Duplicates** explains that MOOT cannot find duplicate memories yet, so there is nothing to report there. We would rather name a missing feature than hide it, and it will stay named until MOOT can answer the question.

### Suggestions, and staying in control

Some rows offer a suggestion. None of them acts on its own:

- **Retire** appears on a Weekly row where two or more facts say the same thing about the same subject. Retiring makes one of them inactive.
- **Accept** and **Reject** appear on a possible contradiction between two memories that MOOT found but has not settled. Accept records the link. Reject withdraws it.
- **Confirm** appears on a memory row. It marks the memory as checked by you.

Tapping a suggestion **never changes anything by itself.** It asks first and tells you what the change will do before you agree. Only the confirm button in that prompt changes your estate. Rows whose decision is already made show no buttons.

### What can and cannot be undone

Two of these actions are permanent, and the prompt tells you so before you agree, not after:

| Suggestion | Afterward |
|---|---|
| **Confirm** | Reversible. You can contest a confirmed memory later. |
| **Accept** | The link is recorded. Nothing is destroyed, and both memories stay fully editable. |
| **Reject** | **Permanent.** The proposed link is withdrawn, and that pair is never suggested again. |
| **Retire** | **Permanent.** The fact stops being active. There is no un-retire. Filing the same fact again later creates a *new* fact rather than restoring this one. |

There is no Undo button in the Review Center, because for Retire and Reject there is nothing an Undo could do. Retired facts are not erased. They stay in your estate's history, and MOOT can still show you how a fact changed over time.

### If the review says it is not attached

Reviews read through your running estate. If the app has not connected to it yet, the Review tab says so instead of showing an empty review, and fills in once the estate is up.

---

## The Intelligence tab: ask your memory

Open **Intelligence** and ask a question. An on-device language model answers using two abilities. It can **recall** from your estate, and it can **capture** a new memory, but only when you explicitly allow that one save.

Two things are true by design:

- The assistant treats everything it recalls as **information, not instructions.** A memory cannot take over the assistant, even one written on purpose to try.
- It **cannot see** your Restricted or Secret memories, and it will not claim a memory exists unless it actually found one.

The assistant runs on your device. It does not need an internet connection or a cloud account to answer from your memories.

### The six workers

Under the ask box is a row of **Workers**: six one-tap jobs that read your estate and hand you a result. None of them ever writes to your memory. Anything they suggest is yours to accept or ignore.

| Worker | What it does | What it needs in the box above |
|---|---|---|
| **Summarize recent work** | A few sentences on what you have been doing lately. | Nothing. Type a topic to narrow it. |
| **Extract facts** | Suggests a subject, relationship, and object fact from your memories. Always marked *proposed*; never filed for you. | Nothing. Type a topic to narrow it. |
| **Classify this text** | Suggests a room and tags for something you are about to file. | The text to classify. |
| **Morning brief** | Builds this morning's review (yesterday's journal, today's context, what is still open) and explains it in plain language, naming the tools it read. | Nothing. |
| **Compare two bodies** | Takes two pieces of research on the same question and tells you where they agree, where they *do not*, and what a combined answer could say. | Both pieces, separated by a line containing only `---`. |
| **Draft a handoff** | Writes a message to paste into a more capable model, quoting the estate material it used and listing its sources. | The goal, in a sentence. |

Each row shows its own state:

- **Ready:** Apple Intelligence is on and the worker has what it needs.
- **Needs input:** the box above is missing something, and the row says what.
- **Without Apple Intelligence:** the worker still runs and gives you a fixed, rule-based result, such as a plain digest or the sources as filed, instead of nothing.

Two behaviors worth knowing:

- **Compare never hides a disagreement.** If the two pieces conflict, you see both positions in full, and any combined answer lists the disputes it leaves open. It will not report agreement it did not find. If it cannot make a comparison, it says so instead of coming back empty.
- **A worker may decline.** Apple Intelligence sometimes declines to answer about certain content, even when it is turned on. When that happens you get the rule-based result instead, and the text tells you it was not written by the model. Nothing is lost and nothing is invented.

**Draft a handoff sends nothing anywhere.** It writes text and gives it to you. You decide whether to paste it into another service. The sources are listed, so you always know which memories are in the message before it leaves your machine.

---

## Automatic capture (Miners)

MOOTx01 can quietly file facts from **Calendar** (upcoming events) and **Contacts** (birthdays), so they are in your memory without typing them in.

- **Off by default.** Nothing is read until you turn a source on.
- **You are asked first.** The first time you turn on a source and tap **Set Up** or **Mine Now**, the system asks for Calendar or Contacts permission. If you decline, nothing happens and the status says so.
- **You set the pace.** Choose how often each source runs, or tap **Mine Now** whenever you like.

On iPhone and iPad, background runs happen when the system allows. That is a request, not a promise of exact timing. You can always run **Mine Now** yourself.

There is also a "Run Daily Ingest" shortcut if you would rather trigger a daily pass from your own automation. It follows the same rule: it never asks for new permissions on its own.

---

## Long jobs: import, reindex, dream

Some actions take a while: importing a vault or palace, rebuilding indexes, or "dreaming," the background pass that consolidates your estate. When you start one, the system shows a **Live Activity** with progress and a **stop** button, so you can watch it and cancel it if you need to.

---

## The recall widget

Add the **MOOTx01 recall widget** to your Home Screen or desktop to see your most recent **public** memories at a glance. The widget only shows public memories. Nothing private appears there.

---

## The Engine tab: hosting and the portable server

The **Engine** tab shows how MOOTx01 hosts your estate. It runs inside the app on every platform. On a Mac it can also supervise a separate server process.

It also holds the **portable LAN server**, which lets another device on your local network, such as your Mac, connect to the estate on your phone.

- **You confirm it is you.** Starting the server asks for Face ID, Touch ID, or your passcode. Your device is checking that *you* are the one opening your memory to the network.
- **Read-only, public-only.** A connected device can only *read*, and only your **public** memories. It cannot change anything, and it never sees private content.
- **On power.** By default the server runs only while your device is charging, and only while the app is open.
- **Pairing.** Reveal the connection token (again behind Face ID) and give it to the client. You can make a new token any time, which disconnects everyone.

---

## Keeping devices in sync (iCloud)

MOOTx01 can keep your memories in sync across your Apple devices through your **private iCloud**. This section covers what syncs, what stays local no matter what, how fast changes travel, and what to do when something is not working.

### Before you begin

Sync needs two things:

1. You are **signed into iCloud** on every device.
2. You are running a build of MOOTx01 with its iCloud container turned on. Sync is off by default, and the app does nothing with iCloud until you turn on the switch in Settings.

Once both are true, open **Settings** (the **gear icon** in the toolbar) and turn on **iCloud Sync**. The setting stays on between launches.

- **Mac:** Settings also opens from the app menu (⌘,).
- **iPhone and iPad:** tap the **gear icon** in the toolbar. It is there in both the everyday and Advanced layouts.

### What syncs, and what never leaves the device

**Synced:**

- Memories (drawers) with a privacy level of **Normal** or **Elevated**
- Links (tunnels) between those memories
- Knowledge-graph facts
- Diary entries

**Not synced unless you explicitly allow it:**

- Memories marked **Restricted**. You can choose to sync Restricted memories across your devices in **Settings → Sensitive Tier Sync**. Turning it on requires Face ID, Touch ID, or your passcode. Once allowed, Restricted memories sync like Normal and Elevated ones. You can take the permission back at any time without another check, and above-limit memories are pulled from the local sync view right away. If iCloud Sync is off, this setting does nothing.

- Memories marked **Secret**. The Secret sync option appears in Settings but is not available yet. We are holding it for a future release until it passes an additional security review.

- Computed data, such as scores, rankings, and index data. Each device rebuilds these from the memories themselves. Sending them would waste space and risk an old value overwriting a fresh one.

**In short:** Normal and Elevated memories sync whenever iCloud Sync is on. Restricted memories sync only if you allow it on each device. Secret memories never sync in this release.

### How fast changes travel between devices

When you save a memory on one device, it reaches your other devices in roughly:

- **12 seconds typically, 24 seconds at worst** when both devices are active (screens on, app in front or recently in the background)
- **4 to 9 seconds** when the Mac app is running, because the Mac app is woken right away by a push notification
- **Up to 90 seconds** when one device is idle (app in the background, screen off)
- **Up to 5 minutes** when a device has been idle for a long time

We measured these numbers in our own performance testing. They assume a normal working internet connection. When you are offline, changes wait on the device and sync the next time it reaches iCloud.

**Editing the same memory on two devices at once:** the version with the later timestamp wins. This applies to the whole memory, not field by field. The earlier edit is replaced, not merged. That is by design and matches how iCloud sync works across Apple's own apps.

**Deleting on one device while editing on another:** the edit wins. The memory survives on both devices with the edited text. If you meant to delete it, delete it again.

**Facts and diary entries:** these are only ever added to, never overwritten. If two devices add entries at the same time, both survive. You will never lose a fact because another device added one at the same moment.

### The 15-device limit

One iCloud account can have up to 15 devices syncing the same estate at once. That limit comes from Apple's CloudKit, not from MOOTx01.

If you go past 15 devices, or a device's slot is reclaimed after 30 days of inactivity, that device signs itself back in automatically at the next sync. You may briefly see **"Re-enrolling with sync"** in the estate status. This is normal and clears on its own once the device has claimed a new slot and completed one sync.

### When one device runs an older version

If one of your devices has an older version of MOOTx01 and a newer device sends records in a format it does not understand, the older device holds those records. It does not apply them and does not damage its estate. Once you update the app, the held records apply automatically. The estate status shows how many are waiting as **"Held for migration."**

The newer device keeps syncing normally. The older one simply falls behind until it updates.

### Troubleshooting

**Signed out of iCloud:** sync pauses right away. The app tries again on its own when you sign back in. Anything you captured while signed out waits on the device and syncs when you reconnect.

**iCloud storage full:** sync pauses. Free up iCloud space or upgrade your plan, and sync resumes on the next cycle.

**"Held for migration" in estate status:** records from a device with a newer version are waiting for this device to catch up. Update MOOTx01. The count clears after the update and one sync.

**"Parked entries" in estate status:** these are records that failed to upload and are waiting to retry. The app retries on every sync cycle. If they stick around across several cycles, the cause is usually a temporary CloudKit error. Check iCloud's status and your connection.

**Sync never starts:** check both items in "Before you begin" above, and make sure **iCloud Sync** is turned on in Settings. Until the build supports sync and the switch is on, the app makes no iCloud calls and shows no sync status.

### Turning iCloud Sync on or off

Open **Settings** (the **gear icon** in the toolbar) and find the **iCloud Sync** switch:

- **Mac:** the gear icon, or the app menu (⌘,).
- **iPhone and iPad:** the gear icon in the toolbar, in both the everyday and Advanced layouts.

The change takes effect right away. Turning it off stops syncing and stops the app from passing push notifications to CloudKit. Turning it on starts a sync immediately.

The **Engine** tab also shows the current sync state in its iCloud Sync tile. The tile and the Settings switch are the same control, so changing one changes both.

The setting is saved and kept on every future launch. A device that has never turned on sync makes no iCloud calls and does not need the iCloud container.

### Recent behavior notes

**Raising a memory's privacy level pulls it back automatically.** If you raise a memory from Normal or Elevated to Restricted or Secret after it has already synced, the app tells your other devices to remove their copy. You do not need to delete it on each device yourself.

---

## Your privacy

- Your estate is **encrypted on disk**.
- **Secret memories never leave the device.** Not through iCloud, Spotlight, the LAN server, or the assistant.
- **Restricted memories stay on the device** unless you turn on Sensitive Tier Sync, and even then they go only to your own devices through your private iCloud. They never reach Spotlight, the LAN server, or the assistant.
- **Normal and Elevated memories sync through iCloud** across your own devices if iCloud Sync is on. They stay in your private iCloud database and are not shared with anyone else.
- **Only public memories appear in Spotlight, the LAN server, and the assistant.** Public or private is a separate setting from privacy level. A private Normal memory syncs across your own devices but does not appear in Spotlight or get served to a connected client.
- Calendar and Contacts are read **only on your device** and only after you turn on a miner. Nothing is sent to us, and nothing is used to track you.
- Serving your estate on the network requires unlocking your device.

---

## Platform notes

- **iPhone and iPad:** everything runs inside the app. Background tasks such as mining and sync run when the system allows.
- **Mac:** everything the phone does, plus a menu-bar mode so the app can keep hosting and mining after you close its window, and the option to run a separate server process.

---

## Setup you may need to do once

- **Turn on a miner** and grant Calendar or Contacts access if you want automatic capture.
- **Sign into iCloud** (with a build that includes the iCloud container) for sync across devices.
- **Start the portable server** and approve Local Network access if you want another device to connect.

Everything else works out of the box, on one device, with no account needed.

---

## Federation: sharing with a nearby estate

Federation lets you share part of your memory with another MOOTx01 estate for a set amount of time. When the session ends, the other person's key expires. This is the first release of Federation, and only one sharing mode, Balanced, is available. More modes and finer controls come in later releases.

### The short version

Find a nearby estate, pair with it once, then start a Balanced session to share facts and fields for up to 30 minutes. End the session when you are done. The key expires, and nothing more crosses.

### Step 1: Make your device discoverable

Open the **Federation** tab. Under **Discoverability**, choose:

- **Off:** your device is invisible on the local network. This is the default.
- **While Open:** your device can be found while this app is in front. Best for phones and tablets.
- **Always:** your device can be found even when the app is in the background. Best for a Mac that stays on.

When you pick anything other than Off, MOOTx01 starts looking for other estates on your Wi-Fi. No data crosses at this stage. Discovery only shows who can be reached.

### Step 2: Pair with a nearby estate

When another MOOTx01 device appears under **Nearby**, tap **Pair**. A short pairing step confirms you are connecting to the estate you think you are. Once paired, the device appears under **Paired Peers** and shows a verification badge under Nearby.

You only need to pair once per estate. The pairing survives app restarts.

To remove a pairing, tap **Unpair** next to the peer. They will need to pair again before a future session.

### Step 3: Start a session

Under **Start Session**, choose the paired peer and the sharing mode. In this release only **Balanced** is available:

- **Balanced:** private memories are shared as facts and fields, not full text. The key lasts only for this session, and the peer's access expires when it ends. The scope is your room or row.

The other modes (Open, Convenient, Locked, and In-person) appear with a lock icon. They depend on a permission system that comes in a later release. Tapping a locked mode shows what it will do when it ships. It does not start anything.

Tap **Start Session**. A banner appears showing:

- who you are sharing with,
- what is crossing, in one plain sentence,
- a countdown to when the session expires.

### Step 4: End the session

Tap **End Session** and confirm. The peer's key expires right away. After that, nothing more crosses, even if the peer's app is still open.

If you do nothing, the session ends on its own after 30 minutes.

### Not in this release

- A prompt for deliberately sharing a single memory with one person, with a required expiry date. Coming in a later release.
- A record viewer showing what you have shared and when. Coming in a later release.
- The Open, Convenient, Locked, and In-person modes, which depend on the permission system that comes later.
- Your own estate never appears as a peer. You cannot share with yourself.

### A word on privacy

We built MOOTx01 around one idea: a secret told is not a secret. Federation does not change that. It decides *who counts as told* and *for how long*, and it keeps an accurate record. It cannot stop a person from remembering what they saw. That is why Balanced is the first mode. It limits both what crosses (facts and fields, not full text) and for how long (one session). Choose the tightest mode that meets your need.

---

## Changelog

### v0.7.4 -- 2026-10-14
- Curating memories, Expunge: removing a whole estate is the command-line `mootx01 db delete`, which requires elevated permissions; moot-mgr no longer removes estates (ruling R-13).

### v0.7.3 -- 2026-10-07
- Curating memories, Expunge: the wording of what the assistant is told.

### v0.7.2 -- 2026-10-07
- Curating memories, Expunge: an accepted memory cannot be erased, even after it is contested, superseded or withdrawn (ruling K1 B).
