---
title: "MOOTx01 for Everyday Users"
subtitle: "What it is, what gets installed, and what to ask your AI once it is running"
author: "MOOTx01 maintainers"
date: "2026-09-24"
---

# MOOTx01 for Everyday Users

MOOTx01 gives your AI a long-term memory that lives on your own computer.

## The short version

Your AI can only think about what is in front of it right now. That space is called the context window. When the chat ends, it is gone, and the next chat starts from nothing.

MOOTx01 gives your AI somewhere to keep things. We call it a MOOT, or an estate. Your AI can file a note there today and find it again next week, in a different chat, or even in a different AI tool.

Once it is set up, your AI can:

- remember what you decided on a project and why,
- look back at earlier conversations,
- keep facts, notes, and journal entries,
- connect related memories to each other,
- search all of it the next time you ask.

## Why we built it

We got tired of repeating ourselves. Every new chat meant pasting the same background back in. That costs time. It also costs money or usage limits, because AI tools meter how much text they read.

We also found that pasting more text is not the fix. An AI does better when it can search its memory and open only what it needs. That is what MOOTx01 lets it do.

MOOTx01 does not replace your AI. It is not Claude, ChatGPT, Codex, Cursor, or a local model. It is the memory those tools can share.

## What gets installed

A normal install puts these on your computer:

- the `mootx01` command-line tool,
- a small background service that holds your memory,
- settings that connect your AI tools to that service,
- the `moot-mgr` dashboard, where you can look at what is going on,
- the data files for your MOOT.

Two addresses matter:

| What | Address |
|---|---|
| The background service | `http://127.0.0.1:4242` |
| The dashboard | `http://127.0.0.1:4200` |

Both start with `127.0.0.1`. That means only your own computer can reach them. They are not open to the internet.

## What "local" means here

Your memory is stored on your machine by default. Your AI tools talk to it on your machine. You decide what gets written, and you can look at all of it.

We built it this way on purpose. Memory kept on someone else's server can be read by whoever runs that server, and it can disappear if they change their plans. Memory on your machine stays with you when you switch AI tools.

## What ARIA is

ARIA is the small set of words your AI uses to talk to its memory: file this, search for that, link these two, show me the status. Every AI tool uses the same words. That is why a note filed from Claude can be found later from Codex.

You do not need to learn ARIA. Your AI speaks it for you.

## The dashboard

Open `http://127.0.0.1:4200` in a browser to see your MOOT. Depending on your version, it shows health, what has been filed recently, how memories connect, and some controls.

If the dashboard is not running, MOOTx01 still works through your AI and the command line.

## The background service

Without a shared service, every AI tool would start its own copy of MOOTx01 and they would not see each other's memories. The background service at `http://127.0.0.1:4242` fixes that. All your AI tools connect to the same one, so they all share one memory.

## What to ask your AI

Once MOOTx01 is installed and connected, try asking:

    Remember that for this project we prefer small, focused commits.

    Search my MOOT for what we decided about the installer.

    File this as a project memory: the dashboard is on port 4200 and the service is on port 4242.

    Show me the current status of my MOOT.

    What do you remember about this project from earlier sessions?

## Where it stands

MOOTx01 Community Edition 1.1 is released. It installs and runs on your own machine. It is not a cloud service. To see what is installed, run `mootx01 status`.

## What a good AI-assisted install looks like

If you ask an AI assistant to install MOOTx01 for you, it should:

1. Explain what MOOTx01 is in plain words.
2. Ask what computer and which AI tools you use.
3. Tell you what it is about to install.
4. Run the right install command.
5. Check that the service is running.
6. Show you where the dashboard is.
7. Confirm your AI tool can see MOOTx01.
8. File one test memory with you and find it again.
9. Tell you how to fix problems or uninstall.

If it skips the checks, ask it to go back and do them.

## One more step: make your AI use its memory on its own

Installing connects the tools. There is one more step we recommend. Each AI tool has a matching MOOTx01 adapter. With the adapter turned on, your AI checks its memory and files new things without being asked each time.

The adapters are in `apps/moot-agent-skills/`, one folder per tool (Claude, Codex, Cursor, Cline, and others). A good install copies the right one into your AI tool's settings and then tests it with a couple of memory questions. If yours does not offer this, ask for it.
