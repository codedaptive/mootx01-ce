import { atlasView } from '/atlas/atlasView.mjs';
import { areaView } from '/area/areaView.mjs';

/*
  moot-mgr read-plane dashboard logic.

  Vanilla JS. All data comes from the resident host's loopback GET /api/* endpoints
  (MOOT_MGR SPEC §13). The read views issue only GETs (including the SSE
  GET /api/events?stream=1). Two control calls are the exceptions, each made only
  when the user presses its button: the Daemon lane view's connect panel
  (modules/lanePanel.js, joined after this file in the served /app.js) POSTs the
  three manager-lane verbs of the HTTP control surface, and the Topology bar's
  Make default (modules/topologyMakeDefault.js) POSTs
  /api/control/topology/default-view with the typed control token (MOOT_MGR SPEC
  §14, §17.1). No other control verb is named in the served /app.js. The lane view's feature
  panels call the gated /api/lane/ routes with the typed control token: Estate
  setup (modules/estateSetupPanel.js) GETs /api/lane/estate on its button and
  every 2 s while a migration runs with the panel open, and POSTs each estate
  action on its button (recovery only after Confirm); the Review Center
  (modules/reviewCenterPanel.js) GETs /api/lane/review and a mode's session on
  their buttons and POSTs each review write on its button (reverse and resolving
  a duplicate only after Confirm), then GETs that session once; LAN control,
  Obsidian sync and Transfer (modules/lanControlPanel.js, obsidianSyncPanel.js,
  transferPanel.js) GET their status on Refresh and POST each action on its
  button (stopping LAN sharing, disabling Obsidian sync and cancelling a transfer
  job only after Confirm), and Transfer GETs a submitted job every 2 s while its
  panel is open until the job ends; Service control
  (modules/serviceControlPanel.js) GETs /api/lane/service on Refresh and after
  each POST, and POSTs Start on its button and Stop only after Confirm (moot-mgr
  answers these with launchctl, not the daemon); Hosted estates, Recall,
  Contradictions, Fact review and Proposal review call their routes only on their
  buttons.

  Fields the API does not serve are rendered as "n/a" rather than "pending"
  chips — they are honest absent values, not planned future probes.
*/
(function () {
  "use strict";

  // ----- noun type labels (SubstrateTypes.NounType ordinals) -----
  // Index = nounType integer from EventPayload / GraphNodePayload.
  const NOUN_LABELS = [
    "Drawer",        // 0
    "Tunnel",        // 1
    "KG Fact",       // 2
    "Diary Entry",   // 3
    "Proposal",      // 4
    "Association",   // 5
    "Learned Ref",   // 6
    "Ambient Sample" // 7
  ];

  function nounLabel(n) {
    return (n >= 0 && n < NOUN_LABELS.length) ? NOUN_LABELS[n] : "noun " + n;
  }

  // ----- estate name map -----
  // Built from admin.hosted[] on each estates fetch. Maps UUID → human name.
  // Used throughout to replace raw UUIDs with readable estate names.
  let estateNameMap = new Map();

  function buildEstateNameMap(hosted) {
    estateNameMap = new Map();
    if (!hosted) return;
    hosted.forEach(function (e) {
      if (e.estateUUID && e.estateName) estateNameMap.set(e.estateUUID, e.estateName);
    });
  }

  // Returns the estate name if known, otherwise the first 8 chars of the UUID + "…".
  function estateDisplayName(uuid) {
    if (estateNameMap.has(uuid)) return estateNameMap.get(uuid);
    return uuid && uuid.length > 8 ? uuid.slice(0, 8) + "…" : (uuid || "—");
  }

  // ----- last server payload (shared between views for derived state) -----
  let lastServerData = null;

  // ----- tiny DOM helpers -----
  const $ = (sel, root) => (root || document).querySelector(sel);
  const $$ = (sel, root) => Array.from((root || document).querySelectorAll(sel));
  function el(tag, cls, text) {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  }
  function clear(node) { while (node.firstChild) node.removeChild(node.firstChild); }

  async function getJSON(path, options) {
    const res = await fetch(path, {
      headers: { "Accept": "application/json" },
      signal: options && options.signal,
    });
    if (!res.ok) throw new Error(path + " → " + res.status);
    return res.json();
  }

  // Formatters
  function fmtUptime(secs) {
    secs = Math.max(0, secs | 0);
    const h = Math.floor(secs / 3600), m = Math.floor((secs % 3600) / 60), s = secs % 60;
    // Drop seconds when runtime is ≥1h — "3h 00m" fits a card; "3h 00m 18s" wraps.
    if (h > 0) return h + "h " + String(m).padStart(2, "0") + "m";
    return m + "m " + String(s).padStart(2, "0") + "s";
  }
  function fmtBytes(b) {
    if (b < 1024) return b + " B";
    const u = ["KB", "MB", "GB"]; let v = b / 1024, i = 0;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return v.toFixed(1) + " " + u[i];
  }
  function fmtRelative(isoTs) {
    const ms = Date.parse(isoTs);
    if (isNaN(ms)) return "—";
    const ageSec = Math.round((Date.now() - ms) / 1000);
    if (ageSec < 5) return "just now";
    if (ageSec < 60) return ageSec + "s ago";
    if (ageSec < 3600) return Math.round(ageSec / 60) + "m ago";
    return Math.round(ageSec / 3600) + "h ago";
  }

  // Metric card (in-place update friendly: caller creates once, updates .cval text)
  function metricCard(label, value, unit, tone) {
    const c = el("div", "card");
    c.appendChild(el("div", "clabel", label));
    const v = el("div", "cval" + (tone ? " " + tone : ""));
    v.appendChild(document.createTextNode(String(value)));
    if (unit) v.appendChild(el("span", "cunit", unit));
    c.appendChild(v);
    return c;
  }

  // ----- panel helper -----
  function panelHead(container, title, hint) {
    const row = el("div", "phead-row");
    row.appendChild(el("h2", "phead", title));
    if (hint) row.appendChild(el("span", "phint", hint));
    container.appendChild(row);
    return row;
  }

  // ----- "What are these codes?" explainer -----
  // Plain-language (8th-grade) explanation of FDC classification codes,
  // shown from the lattice table. The key
  // point users trip on: the code is derived from the WORDS in the text,
  // not from the topic, so the code's label can differ from what the item
  // is "about" — that is expected, not a filing error.
  function codesExplainerButton() {
    const b = el("button", "btn btn-what", "What are these codes?");
    b.setAttribute("type", "button");
    b.addEventListener("click", showCodesExplainer);
    return b;
  }

  function showCodesExplainer() {
    if ($("#codesExplainer")) return;   // already open
    const wrap = el("div", "mx-modal-backdrop");
    wrap.id = "codesExplainer";
    const box = el("div", "mx-modal");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    box.setAttribute("aria-labelledby", "codesExplainerTitle");

    const h = el("h2", "mx-modal-title", "What are these codes?");
    h.id = "codesExplainerTitle";
    box.appendChild(h);

    [
      "Every memory that comes in gets a code — like the call number on a " +
      "library book. Nearby numbers mean similar subjects, so related " +
      "memories end up on the same shelf and can be found together.",

      "The computer picks the code by looking at the actual words in the " +
      "text and matching them against a fixed, public list of about a " +
      "thousand subjects. The same words always land on the same code — on " +
      "every computer, with no guessing.",

      "Because the code comes from the words — not from what the item is " +
      "“really about” — the label next to a code can look " +
      "different from your topic. A note about your bakery’s budget " +
      "might file under “Accounting + Bookkeeping,” because budget " +
      "words dominate the text. That’s normal: the code is just the " +
      "shelf where similar-sounding memories sit, and it still groups " +
      "related things together.",
    ].forEach(function (t) { box.appendChild(el("p", "mx-modal-p", t)); });

    const close = el("button", "btn mx-modal-close", "Got it");
    close.setAttribute("type", "button");
    function dismiss() {
      document.removeEventListener("keydown", onKey);
      wrap.remove();
      if (opener && opener.focus) opener.focus();
    }
    function onKey(e) { if (e.key === "Escape") dismiss(); }
    const opener = document.activeElement;
    close.addEventListener("click", dismiss);
    wrap.addEventListener("click", function (e) { if (e.target === wrap) dismiss(); });
    document.addEventListener("keydown", onKey);
    box.appendChild(close);
    wrap.appendChild(box);
    document.body.appendChild(wrap);
    close.focus();
  }

  // ----- top-bar status -----
  function setStatus(running, server) {
    const pill = $("#statusPill"), txt = $("#statusText");
    pill.classList.toggle("running", running);
    pill.classList.toggle("stopped", !running);
    txt.textContent = running ? "RUNNING" : "STOPPED";
    if (server) {
      $("#monIndicator").textContent = server.monitoringEnabled ? "ON" : "OFF";
      $("#uptimeTag").textContent = fmtUptime(server.uptimeSeconds);
      $("#estateCountTag").textContent = String(server.estateCount);
    } else {
      $("#monIndicator").textContent = "—";
      $("#uptimeTag").textContent = "—";
      $("#estateCountTag").textContent = "—";
    }
    const now = new Date();
    $("#lastUpdated").textContent = "updated " +
      String(now.getHours()).padStart(2, "0") + ":" +
      String(now.getMinutes()).padStart(2, "0") + ":" +
      String(now.getSeconds()).padStart(2, "0");
  }

  // =========================================================================
  // OVERVIEW (concept-faithful rebuild)
  // =========================================================================

  // In-place card update: update existing cards' .cval text, or rebuild if count changed.
  function renderOverviewCards(s) {
    const container = $("#ovCards");
    if (!container) return;

    // Card definitions: [label, valueFn, unit, tone]
    const defs = [
      ["Uptime",      () => fmtUptime(s.uptimeSeconds),               null,    null],
      ["Connections", () => s.connections != null ? String(s.connections) : "—", null, "blue"],
      ["Events",      () => s.totalEvents.toLocaleString(),            null,    "orange"],
      ["RPC/s",       () => s.rpcRate != null ? s.rpcRate.toFixed(2) : "—",    null, null],
      ["CPU %",       () => s.cpuPct != null ? s.cpuPct.toFixed(1) : "—",      null, null],
      ["RSS",         () => s.rssMb != null ? s.rssMb.toFixed(1) : "—",        s.rssMb != null ? "MB" : null, null],
    ];

    // In-place update when card count hasn't changed — avoids flicker.
    const existing = $$("#ovCards .card");
    if (existing.length === defs.length) {
      existing.forEach(function (card, i) {
        const valEl = card.querySelector(".cval");
        if (valEl) {
          // Replace text node only; preserve cunit span if present.
          const nodes = Array.from(valEl.childNodes);
          const textNode = nodes.find((n) => n.nodeType === Node.TEXT_NODE);
          const unitSpan = valEl.querySelector(".cunit");
          const newVal = String(defs[i][1]());
          if (textNode) { textNode.textContent = newVal; }
          else { valEl.insertBefore(document.createTextNode(newVal), valEl.firstChild); }
          if (defs[i][2] && !unitSpan) valEl.appendChild(el("span", "cunit", defs[i][2]));
          else if (unitSpan) unitSpan.textContent = defs[i][2] || "";
        }
      });
      return;
    }

    // Rebuild on count change (first load or card set changed).
    clear(container);
    defs.forEach(function (d) {
      container.appendChild(metricCard(d[0], d[1](), d[2], d[3]));
    });
  }

  // Cache key for the last vol-bars render — skip rebuild when data is unchanged
  // so the CSS transition animation doesn't restart on every 5s poll cycle.
  let lastVolBarsKey = "";

  // Time-series volume bars — total event count on Y, time on X.
  // Receives the already-fetched events array from renderOverview; no extra fetch needed.
  function renderVolBars(events) {
    const bars = $("#ovVolBars");
    const axis = $("#ovVolAxis");
    if (!bars) return;

    // Guard: skip rebuild if event data hasn't changed since last render.
    const key = (events ? events.length : 0) + "|" + (events && events.length ? events[events.length - 1].ts : "");
    if (key === lastVolBarsKey) return;
    lastVolBarsKey = key;

    clear(bars);
    if (axis) clear(axis);

    if (!events || !events.length) {
      bars.appendChild(el("div", "empty", "no event data for time-series"));
      return;
    }

    // Parse ISO timestamps, drop invalid, sort ascending.
    const parsed = events
      .map(function (ev) { return Date.parse(ev.ts); })
      .filter(function (t) { return !isNaN(t); })
      .sort(function (a, b) { return a - b; });

    if (!parsed.length) {
      bars.appendChild(el("div", "empty", "no timestamped events"));
      return;
    }

    const tMin = parsed[0];
    const tMax = parsed[parsed.length - 1];
    const rangeMs = Math.max(1, tMax - tMin);

    // Aim for ~16 bars; minimum bucket = 1 minute.
    const NUM_BARS = 16;
    let bucketMs = Math.ceil(rangeMs / NUM_BARS);
    if (bucketMs < 60000) bucketMs = 60000;
    const numBuckets = Math.min(24, Math.ceil(rangeMs / bucketMs) + 1);
    const buckets = new Array(numBuckets).fill(0);

    events.forEach(function (ev) {
      const t = Date.parse(ev.ts);
      if (isNaN(t)) return;
      const idx = Math.min(Math.floor((t - tMin) / bucketMs), numBuckets - 1);
      buckets[idx]++;
    });

    const maxCount = Math.max(1, Math.max.apply(null, buckets));

    buckets.forEach(function (count) {
      const bar = el("div", "bar");
      bar.style.height = "3px"; // CSS transition animates to final height
      bar.title = count + " events";
      bars.appendChild(bar);
      setTimeout(function () {
        bar.style.height = Math.max(4, Math.round((count / maxCount) * 100)) + "%";
      }, 60);
    });

    if (axis) {
      function fmtAxisTime(ms) {
        const d = new Date(ms);
        return String(d.getHours()).padStart(2, "0") + ":" + String(d.getMinutes()).padStart(2, "0");
      }
      axis.appendChild(el("span", null, fmtAxisTime(tMin)));
      axis.appendChild(el("span", null, fmtAxisTime(tMax)));
    }
  }

  // Ranked horizontal bar list (concept "Top tools" — top observers by total calls).
  function renderTopObs(s) {
    const container = $("#ovTopObsList");
    if (!container) return;
    clear(container);

    if (!s || !s.byDropbox || !s.byDropbox.length) {
      container.appendChild(el("div", "empty", "no observer activity yet"));
      return;
    }
    const sorted = s.byDropbox.slice()
      .sort((a, b) => (b.metricCount + b.eventCount) - (a.metricCount + a.eventCount))
      .slice(0, 5);
    const maxTotal = Math.max(1, sorted[0].metricCount + sorted[0].eventCount);

    sorted.forEach(function (d) {
      const total = d.metricCount + d.eventCount;
      const item = el("div", "item");
      item.appendChild(el("span", "name", d.name));
      const meter = el("div", "meter");
      const fill = document.createElement("i");
      fill.style.width = Math.round((total / maxTotal) * 100) + "%";
      meter.appendChild(fill);
      item.appendChild(meter);
      item.appendChild(el("span", "n", total.toLocaleString()));
      container.appendChild(item);
    });
  }

  // Capabilities panel (concept .cap style — LED + .nm label + .ds descriptor right-aligned).
  function renderOverviewCaps(s) {
    const container = $("#ovCapList");
    if (!container) return;
    clear(container);

    const rows = [
      { label: "Monitoring",  desc: s ? (s.monitoringEnabled ? "ON" : "OFF") : "—", on: !!(s && s.monitoringEnabled) },
      { label: "Stats store", desc: s ? fmtBytes(s.storeSizeBytes) : "—",           on: !!(s && s.storeSizeBytes > 0) },
      { label: "Kernel",      desc: (s && s.kernelBackend) || "—",                   on: !!(s && s.kernelBackend) },
    ];
    const caps = s && s.capabilities ? s.capabilities : [];
    caps.forEach(function (name) { rows.push({ label: name, desc: "active", on: true }); });

    rows.forEach(function (r) {
      const div = el("div", "cap");
      div.appendChild(el("span", "led " + (r.on ? "on" : "off")));
      div.appendChild(el("span", "nm", r.label));
      div.appendChild(el("span", "ds", r.desc));
      container.appendChild(div);
    });
    if (!caps.length) {
      const note = el("div", "cap");
      note.style.opacity = "0.5";
      note.appendChild(el("span", "led off"));
      note.appendChild(el("span", "nm", "NeuronKit capabilities"));
      note.appendChild(el("span", "ds", "not reported"));
      container.appendChild(note);
    }
  }

  // Health check list (concept .health li — circular .check icon + .txt label + .sub detail).
  function renderOverviewHealth(s, c) {
    const ul = $("#ovHealthList");
    if (!ul) return;
    clear(ul);
    const running = !!s && $("#statusPill").classList.contains("running");

    // WAL frame count: 0 is ideal (fully checkpointed). Warn above 500 frames.
    const walFrames = s && s.storeWalFrameCount != null ? s.storeWalFrameCount : null;
    const walOk     = walFrames === null || walFrames < 500;

    // Cache hit ratio: nil → n/a; <0.80 → warn (cache pressure).
    const cacheRatio  = s && s.storeCacheHitRatio != null ? s.storeCacheHitRatio : null;
    const cacheOk     = cacheRatio === null || cacheRatio >= 0.80;
    const cachePct    = cacheRatio !== null ? (cacheRatio * 100).toFixed(1) + "%" : "—";

    // Freelist ratio: free pages / total pages. >10 % suggests fragmentation.
    const pageCount   = s && s.storePageCount != null ? s.storePageCount : null;
    const freePages   = s && s.storeFreelistPageCount != null ? s.storeFreelistPageCount : null;
    const fragRatio   = (pageCount && pageCount > 0 && freePages !== null)
                          ? freePages / pageCount : null;
    const fragOk      = fragRatio === null || fragRatio < 0.10;
    const fragDetail  = fragRatio !== null
                          ? freePages + " free / " + pageCount + " pages"
                          : (pageCount !== null ? pageCount + " pages" : "—");

    const checks = [
      [running ? "✓" : "!", running ? "ok" : "warn", "Server running",  running ? "RUNNING" : "STOPPED"],
      [s && s.monitoringEnabled ? "✓" : "!", s && s.monitoringEnabled ? "ok" : "warn",
       "Monitoring", s ? (s.monitoringEnabled ? "ON" : "OFF") : "—"],
      [s ? "✓" : "—", s ? "ok" : "warn", "Stats store",
       s ? fmtBytes(s.storeSizeBytes) + (s.storeRowCount != null ? " · " + s.storeRowCount + " rows" : "") : "—"],
      [c ? "✓" : "—", "ok", "Retention", c ? c.retentionSeconds + "s" : "—"],
      [walFrames !== null ? (walOk ? "✓" : "!") : "—", walOk ? "ok" : "warn",
       "WAL frames", walFrames !== null ? walFrames + (walOk ? "" : " (high)") : "—"],
      [cacheRatio !== null ? (cacheOk ? "✓" : "!") : "—", cacheOk ? "ok" : "warn",
       "Cache hit", cachePct],
      [fragRatio !== null ? (fragOk ? "✓" : "!") : "—", fragOk ? "ok" : "warn",
       "Fragmentation", fragDetail],
    ];
    checks.forEach(function (r) {
      const li = el("li");
      const check = el("span", "check " + r[1], r[0]);
      check.setAttribute("aria-hidden", "true");
      li.appendChild(check);
      const textDiv = el("div");
      textDiv.appendChild(el("div", "txt", r[2]));
      textDiv.appendChild(el("div", "sub", r[3]));
      li.appendChild(textDiv);
      ul.appendChild(li);
    });
  }

  // Live feed (concept .feed .ev — time · method orange · session · latency).
  async function renderMiniFeeed(events) {
    const feed = $("#ovMiniFeeed");
    if (!feed) return;
    clear(feed);
    if (!events || !events.length) {
      feed.appendChild(el("div", "empty", "no recent events"));
      return;
    }
    events.slice(0, 10).forEach(function (ev) {
      const div = el("div", "ev");
      const tsDate = ev.ts ? new Date(ev.ts) : null;
      const timeStr = tsDate ?
        String(tsDate.getHours()).padStart(2, "0") + ":" +
        String(tsDate.getMinutes()).padStart(2, "0") + ":" +
        String(tsDate.getSeconds()).padStart(2, "0") : "—";
      div.appendChild(el("span", "t", timeStr));
      div.appendChild(el("span", "m", ev.kind + " · " + nounLabel(ev.nounType)));
      div.appendChild(el("span", "d", estateDisplayName(ev.estate)));
      div.appendChild(el("span", "lat", "—"));
      feed.appendChild(div);
    });
  }

  // Busiest-estates bar chart (Row 4). Sorts by eventCount descending, shows
  // top 5. Degrades gracefully when the estates list is absent or empty.
  function renderBusiestEstates(estates) {
    const container = $("#ovBusiestList");
    if (!container) return;
    clear(container);

    if (!estates || !estates.length) {
      container.appendChild(el("div", "empty", "no estate activity yet"));
      return;
    }
    // Top 5 by event count. Ties broken by most recent last-event timestamp.
    const sorted = estates.slice()
      .sort((a, b) => (b.eventCount || 0) - (a.eventCount || 0))
      .slice(0, 5);
    const maxCount = Math.max(1, sorted[0].eventCount || 0);

    sorted.forEach(function (e) {
      const count = e.eventCount || 0;
      const row = el("div", "bar-row");
      row.appendChild(el("span", "bar-name", estateDisplayName(e.id)));
      const track = el("div", "bar-track");
      const fill = el("div", "bar-fill");
      fill.style.width = Math.round((count / maxCount) * 100) + "%";
      track.appendChild(fill);
      row.appendChild(track);
      row.appendChild(el("span", "bar-count", count.toLocaleString()));
      container.appendChild(row);
    });
  }

  async function renderOverview() {
    let s = null, c = null, events = [], estates = [];
    try {
      s = await getJSON("/api/server");
      lastServerData = s;
      setStatus(true, s);
    } catch (e) {
      setStatus(false, null);
      const cards = $("#ovCards");
      if (cards) { clear(cards); cards.appendChild(el("div", "empty", "server unreachable — " + e.message)); }
    }
    try { c = await getJSON("/api/config"); } catch (_) { /* health panel degrades */ }
    try {
      const ep = await getJSON("/api/events");
      events = ep.events || [];
    } catch (_) { /* mini-feed degrades */ }
    try {
      // Fetch estates for busiest-estates ranking. Degrades gracefully when
      // the endpoint is unavailable — the panel shows "no estate activity yet".
      const ep = await getJSON("/api/estates");
      buildEstateNameMap((ep.admin && ep.admin.hosted) ? ep.admin.hosted : []);
      estates = ep.estates || [];
    } catch (_) { /* busiest-estates panel degrades silently */ }

    if (s) {
      renderOverviewCards(s);
      renderVolBars(events);
      renderTopObs(s);
      renderOverviewCaps(s);
    }
    renderOverviewHealth(s, c);
    await renderMiniFeeed(events);
    renderBusiestEstates(estates);
  }

  // =========================================================================
  // RESOURCES (estate content surfaces)
  // =========================================================================

  async function renderResources() {
    const body = $("#resourcesBody");
    if (!body) return;
    clear(body);
    try {
      const p = await getJSON("/api/estates");
      buildEstateNameMap((p.admin && p.admin.hosted) ? p.admin.hosted : []);
      const estates = p.estates || [];
      if (!estates.length) {
        const tr = el("tr"); const td = el("td"); td.colSpan = 7;
        td.appendChild(el("span", "empty", "no estates observed"));
        tr.appendChild(td); body.appendChild(tr); return;
      }
      estates.forEach(function (e) {
        const tr = el("tr");
        tr.appendChild(el("td", null, estateDisplayName(e.id)));
        // contentCounts is nil when admin plane is absent or estate not provisioned locally.
        const cc = e.contentCounts;
        function tdCount(n) {
          const td = document.createElement("td");
          td.className = ""; td.style.fontFamily = "var(--font-m)"; td.style.fontSize = "12px";
          if (n == null) { td.textContent = "—"; td.className = "td-na"; }
          else td.textContent = n.toLocaleString();
          return td;
        }
        tr.appendChild(tdCount(cc ? cc.wingCount : null));
        tr.appendChild(tdCount(cc ? cc.drawerCount : null));
        tr.appendChild(tdCount(cc ? cc.kgFactCount : null));
        tr.appendChild(tdCount(cc ? cc.diaryEntryCount : null));
        tr.appendChild(tdCount(cc ? cc.proposalCount : null));
        tr.appendChild(el("td", null, e.eventCount.toLocaleString()));
        body.appendChild(tr);
      });
      if (!estates.some((e) => e.contentCounts)) {
        const note = document.createElement("tr");
        const td = document.createElement("td"); td.colSpan = 7;
        td.style.padding = "8px 10px";
        td.style.fontSize = "11px"; td.style.color = "var(--muted)";
        td.style.fontStyle = "italic";
        td.textContent = "Content counts require the admin plane — shown as — for observer-only mode.";
        note.appendChild(td); body.appendChild(note);
      }
    } catch (e) {
      const tr = el("tr"); const td = el("td"); td.colSpan = 7;
      td.appendChild(el("span", "empty", "estates unreachable — " + e.message));
      tr.appendChild(td); body.appendChild(tr);
    }
  }

  // =========================================================================
  // CONNECTS (observer dropbox connections)
  // =========================================================================

  async function renderConnects() {
    const body = $("#connectsBody");
    if (!body) return;
    clear(body);
    try {
      const s = await getJSON("/api/server");
      lastServerData = s;
      const dropboxes = s.byDropbox || [];
      if (!dropboxes.length) {
        const tr = el("tr"); const td = el("td"); td.colSpan = 6;
        td.appendChild(el("span", "empty", "no observer dropboxes observed yet"));
        tr.appendChild(td); body.appendChild(tr); return;
      }
      dropboxes.forEach(function (d) {
        const tr = el("tr");
        tr.appendChild(el("td", null, d.name));
        // Transport is always "local" — ObserverSink is process-internal.
        const tdT = el("td"); tdT.style.fontFamily = "var(--font-m)"; tdT.style.fontSize = "11px";
        tdT.style.color = "var(--muted)"; tdT.textContent = "local";
        tr.appendChild(tdT);
        tr.appendChild(el("td", null, d.metricCount.toLocaleString()));
        tr.appendChild(el("td", null, d.eventCount.toLocaleString()));
        const total = d.metricCount + d.eventCount;
        tr.appendChild(el("td", null, total.toLocaleString()));
        const lastTd = el("td", null, d.lastSeenISO ? fmtRelative(d.lastSeenISO) : "—");
        lastTd.title = d.lastSeenISO || "";
        tr.appendChild(lastTd);
        body.appendChild(tr);
      });
    } catch (e) {
      const tr = el("tr"); const td = el("td"); td.colSpan = 6;
      td.appendChild(el("span", "empty", "server unreachable — " + e.message));
      tr.appendChild(td); body.appendChild(tr);
    }
  }

  // =========================================================================
  // ESTATES
  // =========================================================================

  async function renderEstates() {
    const list = $("#estatesList");
    clear(list);
    try {
      const p = await getJSON("/api/estates");
      const adminHosted = (p.admin && p.admin.hosted) ? p.admin.hosted : [];
      buildEstateNameMap(adminHosted);
      const eventEstates = p.estates || [];

      if (adminHosted.length === 0 && eventEstates.length === 0) {
        const fr = el("div", "first-run");
        const frIcon = el("span", "fr-icon", "◊");
        frIcon.setAttribute("aria-hidden", "true");
        fr.appendChild(frIcon);
        fr.appendChild(el("h2", null, "No estates provisioned yet"));
        fr.appendChild(el("p", null, "Add your first estate from the menu-bar ↑"));
        list.appendChild(fr);
        return;
      }

      const evMap = Object.create(null);
      eventEstates.forEach((e) => { evMap[e.id] = e; });

      if (adminHosted.length > 0) {
        adminHosted.forEach((entry) => {
          const card = el("div", "estate");
          card.appendChild(el("div", "ename", entry.estateName || entry.estateUUID));

          const badges = el("div", "badge-row");
          const kindCls = entry.kind === "GLK" ? "glk"
            : entry.kind === "CorpusOnly" ? "corpusonly" : "locusonly";
          badges.appendChild(el("span", "badge badge-kind " + kindCls, entry.kind));
          const bEl = el("span", "badge badge-backend" + (entry.backend === "InMemory" ? " inmemory" : ""));
          bEl.textContent = (entry.backend === "InMemory" ? "⚠ " : "") + entry.backend;
          badges.appendChild(bEl);
          const mountCls = entry.mountState === "mounted" ? "mounted"
            : entry.mountState === "quiesced" ? "quiesced"
            : entry.mountState === "draining" ? "draining" : "";
          const mEl = el("span", "badge badge-mount " + mountCls);
          mEl.appendChild(el("span", "mount-dot"));
          mEl.appendChild(document.createTextNode(entry.mountState || "unknown"));
          badges.appendChild(mEl);
          const dEl = el("span", "badge badge-duty");
          dEl.setAttribute("aria-label", "duty: " + (entry.dutyState || "unknown"));
          dEl.appendChild(document.createTextNode(entry.dutyState || "—"));
          badges.appendChild(dEl);
          card.appendChild(badges);
          card.appendChild(el("hr", "estate-divider"));

          const ev = evMap[entry.estateUUID];
          const r1 = el("div", "erow");
          r1.appendChild(el("span", null, "Events"));
          r1.appendChild(el("b", null, ev ? String(ev.eventCount) : "0"));
          card.appendChild(r1);
          const r2 = el("div", "erow");
          r2.appendChild(el("span", null, "Last"));
          r2.appendChild(el("b", null, (ev && ev.lastEventTs) ? ev.lastEventTs : "—"));
          card.appendChild(r2);

          const actions = el("div", "estate-actions");
          const btnQ = el("button", "btn btn-ghost", "Quiesce");
          btnQ.disabled = true; btnQ.title = "manage from the native menu-bar";
          const btnD = el("button", "btn btn-ghost", "Drain");
          btnD.disabled = true; btnD.title = "manage from the native menu-bar";
          actions.appendChild(btnQ); actions.appendChild(btnD);
          card.appendChild(actions);
          list.appendChild(card);
        });
      } else if (eventEstates.length > 0) {
        list.appendChild(el("div", "estates-section-label",
          "No admin-hosted estates. Add one from the native menu-bar."));
      }

      const adminUUIDs = new Set(adminHosted.map((e) => e.estateUUID));
      const external = eventEstates.filter((e) => !adminUUIDs.has(e.id));
      if (external.length > 0) {
        list.appendChild(el("div", "estates-section-label", "EXTERNAL REPORTERS"));
        external.forEach((e) => {
          const card = el("div", "estate");
          card.appendChild(el("div", "ename", estateDisplayName(e.id)));
          const r1 = el("div", "erow");
          r1.appendChild(el("span", null, "events")); r1.appendChild(el("b", null, String(e.eventCount)));
          card.appendChild(r1);
          const r2 = el("div", "erow");
          r2.appendChild(el("span", null, "last event"));
          r2.appendChild(el("b", null, e.lastEventTs || "—"));
          card.appendChild(r2);
          list.appendChild(card);
        });
      }
    } catch (e) {
      list.appendChild(el("div", "empty", "estates unreachable — " + e.message));
    }
  }

  // =========================================================================
  // PIPELINE
  // =========================================================================

  function updateStageValue(dataStageKey, val) {
    const st = $("[data-stage='" + dataStageKey + "']", $("#pipelineStrip"));
    if (!st) return;
    const valEl = st.querySelector(".sval");
    if (valEl) {
      valEl.textContent = (val === null || val === undefined) ? "—" : String(val);
      st.classList.remove("pending");
    }
  }

  // Render backpressure as pill cards — one card per stat.
  function renderBackpressurePills(selector, q) {
    const container = $(selector);
    if (!container) return;
    clear(container);
    if (!q) {
      container.appendChild(el("div", "empty", "no queue data for this estate"));
      return;
    }
    const stats = [
      ["depth",        q.depth != null ? q.depth.toFixed(0) : null],
      ["p50 ms",       q.latencyP50Ms != null ? q.latencyP50Ms.toFixed(1) : null],
      ["p95 ms",       q.latencyP95Ms != null ? q.latencyP95Ms.toFixed(1) : null],
      ["hol age s",    q.headOfLineAgeS != null ? q.headOfLineAgeS.toFixed(1) : null],
      ["idle ∅empty",  q.idleNonempty != null ? (q.idleNonempty ? "yes" : "no") : null],
      ["gate admits",  q.gateAdmitCount != null ? q.gateAdmitCount.toFixed(0) : null],
      ["gate rejects", q.gateRejectCount != null ? q.gateRejectCount.toFixed(0) : null],
    ];
    stats.forEach(function (s) {
      const card = el("div", "bpcard");
      card.appendChild(el("div", "bpl", s[0]));
      const vEl = el("div", "bpv" + (s[1] == null ? " na" : ""), s[1] != null ? s[1] : "—");
      card.appendChild(vEl);
      container.appendChild(card);
    });
  }

  async function renderPipeline() {
    const strip = $("#pipelineStrip");
    clear(strip);
    const stageDefs = [
      { name: "intake",      dataStage: null },
      { name: "write-gate",  dataStage: "gateAdmit" },
      { name: "queue depth", dataStage: "queueDepth" },
      { name: "drain",       dataStage: null },
      { name: "enrichment",  dataStage: null },
    ];
    stageDefs.forEach(({ name, dataStage }, i) => {
      const st = el("div", "stage pending");
      if (dataStage) st.setAttribute("data-stage", dataStage);
      st.appendChild(el("div", "sname", name));
      st.appendChild(el("div", "sval", "—"));
      strip.appendChild(st);
      if (i < stageDefs.length - 1) strip.appendChild(el("span", "arrow", "→"));
    });

    let eq = null;
    try {
      const ep = await getJSON("/api/estates");
      buildEstateNameMap((ep.admin && ep.admin.hosted) ? ep.admin.hosted : []);
      const sel = $("#pipelineEstate");
      const prevVal = sel.value;
      const allIds = new Set();
      ((ep.admin && ep.admin.hosted) ? ep.admin.hosted : []).forEach((e) => allIds.add(e.estateUUID));
      (ep.estates || []).forEach((e) => allIds.add(e.id));
      const ids = Array.from(allIds).sort();
      const existingIds = Array.from(sel.options).slice(1).map((o) => o.value);
      if (ids.join(",") !== existingIds.join(",")) {
        clear(sel);
        sel.appendChild(new Option("all", ""));
        ids.forEach((id) => {
          const label = estateDisplayName(id);
          sel.appendChild(new Option(label === id ? id : label + " (" + id.slice(0,8) + "…)", id));
        });
      }
      if (prevVal && Array.from(sel.options).some((o) => o.value === prevVal)) sel.value = prevVal;
      const estateFilter = sel.value;
      if (estateFilter && ep.estates) {
        eq = ep.estates.find((e) => e.id === estateFilter) || null;
      } else if (ep.estates && ep.estates.length > 0) {
        eq = ep.estates.find((e) => e.queue) || ep.estates[0] || null;
      }
    } catch (_) { /* estate selector degrades gracefully */ }

    if (eq && eq.queue) {
      const q = eq.queue;
      updateStageValue("queueDepth", q.depth != null ? q.depth.toFixed(0) : "—");
      updateStageValue("gateAdmit", q.gateAdmitCount != null ? q.gateAdmitCount.toFixed(0) : "—");
      renderBackpressurePills("#pipelineBackpressure", q);
    } else {
      renderBackpressurePills("#pipelineBackpressure", null);
    }

    const flow = $("#pipelineFlow");
    clear(flow);
    const estateFilter = $("#pipelineEstate").value;
    try {
      const p = await getJSON("/api/events");
      const recent = p.events.slice(0, 12);
      let rowsShown = 0;
      recent.forEach((ev) => {
        if (estateFilter && ev.estate !== estateFilter) return;
        rowsShown++;
        const row = el("div", "frow");
        row.appendChild(el("span", null, ev.ts));
        const k = el("span", "k " + (ev.kind === "capture" ? "capture" : ev.kind === "think" ? "think" : ""), ev.kind);
        row.appendChild(k);
        row.appendChild(el("span", null, "estate=" + estateDisplayName(ev.estate)));
        row.appendChild(el("span", null, "via " + ev.dropbox));
        flow.appendChild(row);
      });
      if (!rowsShown) flow.appendChild(el("div", "empty", "no recent flow"));
      const cutoffMs = Date.now() - 60000;
      const recentCount = p.events.filter((ev) => {
        const ms = Date.parse(ev.ts);
        return !isNaN(ms) && ms >= cutoffMs;
      }).length;
      const rateChip = el("div", "flow-rate" + (recentCount > 10 ? " flow-rate-active" : ""));
      rateChip.textContent = recentCount + " events/min";
      flow.appendChild(rateChip);
    } catch (e) {
      flow.appendChild(el("div", "empty", "events unreachable — " + e.message));
    }
  }

  // =========================================================================
  // ACTIVITY + SSE live tail
  // =========================================================================

  let sse = null, ssePaused = false, activityRows = [];
  const ACTIVITY_CAP = 500;
  let kindFilter = null;
  let expandedIdx = null;

  function activityMatches(ev, q) {
    if (kindFilter && ev.kind !== kindFilter) return false;
    if (!q) return true;
    q = q.toLowerCase();
    // Match against the human-readable name too, not just the raw UUID.
    const estateName = estateDisplayName(ev.estate).toLowerCase();
    return (ev.estate || "").toLowerCase().includes(q)
        || estateName.includes(q)
        || (ev.kind || "").toLowerCase().includes(q)
        || (ev.dropbox || "").toLowerCase().includes(q)
        || nounLabel(ev.nounType).toLowerCase().includes(q);
  }

  function handleRowClick(body, ev, idx) {
    if (expandedIdx === idx) {
      const next = this.nextSibling;
      if (next && next.classList && next.classList.contains("row-expand")) body.removeChild(next);
      this.setAttribute("aria-expanded", "false");
      expandedIdx = null;
      return;
    }
    if (expandedIdx !== null) {
      const prevTr = body.querySelector("tr[data-idx='" + expandedIdx + "']");
      if (prevTr) {
        prevTr.setAttribute("aria-expanded", "false");
        const prevNext = prevTr.nextSibling;
        if (prevNext && prevNext.classList && prevNext.classList.contains("row-expand")) {
          body.removeChild(prevNext);
        }
      }
    }
    expandedIdx = idx;
    this.setAttribute("aria-expanded", "true");
    const detailTr = el("tr", "row-expand");
    detailTr.setAttribute("aria-hidden", "true");
    const detailTd = el("td");
    detailTd.colSpan = 5;

    // Concept .insp-inner: 2-column — Event (left) + Context (right)
    const inner = el("div", "insp-inner");

    const leftDiv = el("div");
    leftDiv.appendChild(el("span", "sec-lab", "Event"));
    const grid1 = el("div", "expand-grid");
    [["timestamp", ev.ts],
     ["kind", ev.kind],
     ["noun", nounLabel(ev.nounType) + " (" + ev.nounType + ")"],
     ["dropbox", ev.dropbox]].forEach(function (pair) {
      grid1.appendChild(el("span", "exp-key", pair[0]));
      grid1.appendChild(el("span", "exp-val", pair[1]));
    });
    leftDiv.appendChild(grid1);
    inner.appendChild(leftDiv);

    const rightDiv = el("div");
    rightDiv.appendChild(el("span", "sec-lab", "Context"));
    const grid2 = el("div", "expand-grid");
    [["estate (name)", estateDisplayName(ev.estate)],
     ["estate (uuid)", ev.estate]].forEach(function (pair) {
      grid2.appendChild(el("span", "exp-key", pair[0]));
      grid2.appendChild(el("span", "exp-val", pair[1]));
    });
    rightDiv.appendChild(grid2);
    inner.appendChild(rightDiv);

    detailTd.appendChild(inner);
    detailTr.appendChild(detailTd);
    body.insertBefore(detailTr, this.nextSibling);
  }

  function paintActivity() {
    const body = $("#activityBody");
    const q = $("#activityFilter").value.trim();
    clear(body);
    expandedIdx = null;
    const shown = activityRows.filter((ev) => activityMatches(ev, q));
    if (!shown.length) {
      const tr = el("tr"); const td = el("td"); td.colSpan = 5;
      td.appendChild(el("span", "empty", (q || kindFilter) ? "no rows match the filter" : "no events recorded"));
      tr.appendChild(td); body.appendChild(tr); return;
    }
    shown.forEach((ev, i) => {
      const tr = el("tr");
      tr.dataset.idx = String(i);
      tr.tabIndex = 0;
      tr.setAttribute("role", "button");
      tr.setAttribute("aria-expanded", "false");

      // Time: HH:MM:SS (ISO timestamp formatted, not raw string)
      const tsDate = ev.ts ? new Date(ev.ts) : null;
      const timeStr = tsDate ?
        String(tsDate.getHours()).padStart(2, "0") + ":" +
        String(tsDate.getMinutes()).padStart(2, "0") + ":" +
        String(tsDate.getSeconds()).padStart(2, "0") : (ev.ts || "—");
      tr.appendChild(el("td", null, timeStr));

      // Method: concept .lex chip — kind · noun label
      const methodTd = el("td");
      const chip = el("span", "lex " + (ev.kind || ""), ev.kind + " · " + nounLabel(ev.nounType));
      chip.setAttribute("aria-label", ev.kind + " " + nounLabel(ev.nounType));
      methodTd.appendChild(chip);
      tr.appendChild(methodTd);

      // Session: estate display name (UUID→name via estateNameMap)
      tr.appendChild(el("td", null, estateDisplayName(ev.estate)));

      // Dropbox
      tr.appendChild(el("td", null, ev.dropbox));

      // Status: concept .stat.ok chip with LED dot (always ok — no error concept in observer events)
      const statusTd = el("td");
      const stat = el("span", "stat ok");
      const ledDot = el("span", "led on"); ledDot.setAttribute("aria-hidden", "true");
      stat.appendChild(ledDot);
      stat.appendChild(document.createTextNode(" ok"));
      statusTd.appendChild(stat);
      tr.appendChild(statusTd);

      function activateRow() {
        if (!this.dataset.idx) return;
        handleRowClick.call(this, body, ev, parseInt(this.dataset.idx, 10));
      }
      tr.addEventListener("click", activateRow);
      tr.addEventListener("keydown", function (e) {
        if (e.key === "Enter" || e.key === " ") { e.preventDefault(); activateRow.call(this); }
      });
      body.appendChild(tr);
    });
  }

  function pushEvent(ev) {
    activityRows.unshift(ev);
    if (activityRows.length > ACTIVITY_CAP) activityRows.length = ACTIVITY_CAP;
  }

  async function renderActivity() {
    try {
      // Refresh the estate name map before rendering activity so names are fresh.
      try {
        const ep = await getJSON("/api/estates");
        buildEstateNameMap((ep.admin && ep.admin.hosted) ? ep.admin.hosted : []);
      } catch (_) { /* name map degrades — UUIDs shown */ }
      const p = await getJSON("/api/events");
      activityRows = p.events.slice(0, ACTIVITY_CAP);
    } catch (_) {
      activityRows = [];
    }
    paintActivity();
    startSSE();
  }

  function startSSE() {
    if (ssePaused || sse) return;
    sse = new EventSource("/api/events?stream=1");
    $("#sseState").textContent = "on";
    sse.onmessage = (m) => {
      try { pushEvent(JSON.parse(m.data)); paintActivity(); } catch (_) { }
    };
    sse.onerror = () => { $("#sseState").textContent = "reconnecting"; };
  }
  function stopSSE() {
    if (sse) { sse.close(); sse = null; }
    $("#sseState").textContent = "off";
  }

  // =========================================================================
  // LEXICON — ARIA grammar explorer
  // =========================================================================

  async function renderLexicon() {
    const container = $("#lexiconContent");
    if (!container) return;
    clear(container);

    let lex = null;
    try { lex = await getJSON("/api/lexicon"); } catch (e) {
      container.appendChild(el("div", "empty", "lexicon unreachable — " + e.message));
      return;
    }

    // Summary stat cards
    const totalPairs = Object.values(lex.acceptance)
      .reduce(function (s, vs) { return s + vs.length; }, 0);
    const cardRow = el("div", "cards");
    [
      ["Nouns",      String(lex.nouns.length),      null, null],
      ["Verbs",      String(lex.verbs.length),      null, null],
      ["Adjectives", String(lex.adjectives.length), null, null],
      ["Valid pairs", String(totalPairs),            null, "orange"],
    ].forEach(function (d) { cardRow.appendChild(metricCard(d[0], d[1], d[2], d[3])); });
    container.appendChild(cardRow);

    // Two-column layout: acceptance matrix (2fr left) + verbs + adjectives (1fr right)
    const cols = el("div", "panels-3col");

    // Left: acceptance matrix
    const matrixPanel = el("div", "panel panel-2col");
    panelHead(matrixPanel, "Acceptance Matrix", "verb × noun");

    const tbl = el("table", "dtable");
    tbl.style.marginTop = "10px";
    const thead = el("thead");
    const hrow = el("tr");
    ["Noun", "Valid Verbs", "Count"].forEach(function (h) { hrow.appendChild(el("th", null, h)); });
    thead.appendChild(hrow);
    tbl.appendChild(thead);

    const tbody = el("tbody");
    lex.nouns.forEach(function (noun) {
      const verbs = (lex.acceptance[noun] || []).slice().sort();
      const tr = el("tr");

      const nounTd = el("td");
      nounTd.style.fontFamily = "var(--font-m)";
      nounTd.style.fontWeight = "600";
      nounTd.style.color = "var(--hi)";
      nounTd.textContent = noun;
      tr.appendChild(nounTd);

      const verbTd = el("td");
      verbTd.style.paddingTop = "8px";
      verbTd.style.paddingBottom = "8px";
      verbTd.style.lineHeight = "2";
      verbs.forEach(function (verb) {
        const chip = el("span", "lex", verb);
        chip.style.marginRight = "5px";
        verbTd.appendChild(chip);
      });
      tr.appendChild(verbTd);

      const cntTd = el("td");
      cntTd.style.fontFamily = "var(--font-m)";
      cntTd.style.color = "var(--muted)";
      cntTd.textContent = String(verbs.length);
      tr.appendChild(cntTd);

      tbody.appendChild(tr);
    });
    tbl.appendChild(tbody);
    matrixPanel.appendChild(tbl);
    cols.appendChild(matrixPanel);

    // Right: verbs panel + adjectives panel stacked
    const rightCol = el("div", "lex-right-col");

    const verbPanel = el("div", "panel");
    panelHead(verbPanel, "Verbs", String(lex.verbs.length));
    const verbCaps = el("div", "caps");
    verbCaps.style.marginTop = "10px";
    lex.verbs.slice().sort().forEach(function (verb) {
      const cap = el("div", "cap");
      cap.appendChild(el("span", "led on"));
      cap.appendChild(el("span", "nm", verb));
      verbCaps.appendChild(cap);
    });
    verbPanel.appendChild(verbCaps);
    rightCol.appendChild(verbPanel);

    const adjPanel = el("div", "panel");
    panelHead(adjPanel, "Adjectives", String(lex.adjectives.length));
    const adjCaps = el("div", "caps");
    adjCaps.style.marginTop = "10px";
    lex.adjectives.slice().sort().forEach(function (adj) {
      const cap = el("div", "cap");
      cap.appendChild(el("span", "led on"));
      cap.appendChild(el("span", "nm", adj));
      adjCaps.appendChild(cap);
    });
    adjPanel.appendChild(adjCaps);
    rightCol.appendChild(adjPanel);

    cols.appendChild(rightCol);
    container.appendChild(cols);
  }

  // =========================================================================
  // LATTICE — LatticeLib / FDC knowledge framework
  // =========================================================================

  async function renderLattice() {
    const container = $("#latticeContent");
    if (!container) return;
    clear(container);

    // Fetch static metadata (version, FDC status) and live address snapshot in
    // parallel. The address snapshot is only available when ARIA_MCP is running.
    let lex = null, snap = null;
    try { lex = await getJSON("/api/lexicon"); } catch (e) {
      container.appendChild(el("div", "empty", "lattice data unreachable — " + e.message));
      return;
    }
    try { snap = await getJSON("/api/lattice"); } catch (_) { snap = null; }

    const addrs = (snap && snap.addresses) ? snap.addresses : [];
    const pending = !snap || snap.pending;

    // Row 1: summary stat cards
    const cardRow = el("div", "cards");
    cardRow.appendChild(metricCard("LatticeLib", lex.latticeVersion || "—", null, null));
    cardRow.appendChild(metricCard("FDC", lex.fdcAvailable ? "active" : "inactive", null, lex.fdcAvailable ? "blue" : null));
    cardRow.appendChild(metricCard("Data bundle", lex.fdcDataVersion || "—", null, null));
    cardRow.appendChild(metricCard("Active addresses", pending ? "—" : String(addrs.length), null, addrs.length > 0 ? "blue" : null));
    container.appendChild(cardRow);

    // Row 2: Framework status (LED caps)
    const statusPanel = el("div", "panel");
    panelHead(statusPanel, "Knowledge Framework Status", null);
    const caps = el("div", "caps");
    caps.style.marginTop = "10px";
    [
      { label: "LatticeLib",                        desc: lex.latticeVersion || "—",                            on: true },
      { label: "FDC (Frame Decimal Classification)", desc: lex.fdcAvailable ? "available" : "unavailable",      on: !!lex.fdcAvailable },
      { label: "FDC data bundle",                    desc: lex.fdcDataVersion || "—",                           on: !!lex.fdcDataVersion },
      { label: "Lattice index (ARIA_MCP)",           desc: pending ? "requires ARIA_MCP" : addrs.length + " active addresses", on: !pending },
    ].forEach(function (r) {
      const cap = el("div", "cap");
      cap.appendChild(el("span", "led " + (r.on ? "on" : "off")));
      cap.appendChild(el("span", "nm", r.label));
      cap.appendChild(el("span", "ds", r.desc));
      caps.appendChild(cap);
    });
    statusPanel.appendChild(caps);
    container.appendChild(statusPanel);

    // Row 3: Active lattice addresses table
    const addrPanel = el("div", "panel");
    const addrHead = panelHead(addrPanel, "Active Lattice Addresses", pending ? "requires ARIA_MCP" : addrs.length + " addresses · sorted by item count");
    addrHead.appendChild(codesExplainerButton());
    if (pending) {
      const note = el("div", "empty");
      note.style.marginTop = "12px";
      note.textContent = "Lattice address data requires ARIA_MCP (127.0.0.1:4242). Start the estate daemon to populate.";
      addrPanel.appendChild(note);
    } else if (addrs.length === 0) {
      const note = el("div", "empty");
      note.style.marginTop = "12px";
      note.textContent = "No anchored drawers yet — lattice addresses appear as content is captured with classification codes.";
      addrPanel.appendChild(note);
    } else {
      const tbl = el("table", "dtable");
      tbl.style.marginTop = "12px";
      const thead = el("thead");
      const hrow = el("tr");
      ["Code", "Classification", "Items"].forEach(function (h) {
        const th = el("th"); th.textContent = h; hrow.appendChild(th);
      });
      thead.appendChild(hrow);
      tbl.appendChild(thead);

      const tbody = el("tbody");
      addrs.forEach(function (a) {
        const tr = el("tr");

        // Code column: monospace orange chip
        const tdCode = el("td");
        const codeSpan = el("span", "cfg-val");
        codeSpan.style.fontFamily = "var(--font-m)";
        codeSpan.style.fontSize = "12px";
        codeSpan.textContent = a.code;
        tdCode.appendChild(codeSpan);
        tr.appendChild(tdCode);

        // Label column: human-readable heading or em-dash when not in frame
        const tdLabel = el("td");
        tdLabel.style.color = a.label ? "var(--fg)" : "var(--hi)";
        tdLabel.textContent = a.label || "—";
        tr.appendChild(tdLabel);

        // Count column: right-aligned
        const tdCount = el("td");
        tdCount.style.textAlign = "right";
        tdCount.style.fontFamily = "var(--font-m)";
        tdCount.style.fontVariantNumeric = "tabular-nums";
        tdCount.textContent = String(a.count);
        tr.appendChild(tdCount);

        tbody.appendChild(tr);
      });
      tbl.appendChild(tbody);
      addrPanel.appendChild(tbl);
    }
    container.appendChild(addrPanel);
  }

  // =========================================================================
  // CONFIGURATION
  // =========================================================================

  async function renderConfiguration() {
    // Fetch both config and server payloads.
    let c = null, s = null, lex = null;
    try { c = await getJSON("/api/config"); } catch (_) { }
    try { s = lastServerData || await getJSON("/api/server"); } catch (_) { }
    try { lex = await getJSON("/api/lexicon"); } catch (_) { }

    // Monitoring panel.
    const cards = $("#configCards");
    if (cards) {
      clear(cards);
      if (c) {
        cards.appendChild(metricCard("Monitoring", c.monitoringEnabled ? "ON" : "OFF", null,
                                     c.monitoringEnabled ? "blue" : null));
        cards.appendChild(metricCard("Retention", c.retentionSeconds, "s"));
        const cut = el("div", "card");
        cut.appendChild(el("div", "clabel", "Last retention cutoff"));
        const v = el("div", "cval"); v.style.fontSize = "14px"; v.style.fontFamily = "var(--font-m)";
        v.textContent = c.retentionCutoff;
        cut.appendChild(v);
        cards.appendChild(cut);
      } else {
        cards.appendChild(el("div", "empty", "config unreachable"));
      }
    }

    // Transport & Protocol panel (two-column left).
    const tGrid = $("#configTransportGrid");
    if (tGrid) {
      clear(tGrid);
      function kvRow(key, val, live) {
        tGrid.appendChild(el("span", "cfg-key", key));
        const cell = el("span", "cfg-val");
        if (live != null) {
          cell.appendChild(el("span", "cfg-val-chip", String(live)));
        } else {
          cell.appendChild(el("span", "cfg-val-na", "n/a"));
        }
        tGrid.appendChild(cell);
      }
      kvRow("Transport", null, "loopback HTTP/1.1");
      kvRow("Protocol version", null, s && s.protoVersion != null ? s.protoVersion : null);
      kvRow("Active connections", null, s && s.connections != null ? s.connections : null);
      kvRow("Read strategy", null, null);   // requires ARIA_MCP config endpoint
      kvRow("Handshake timeout", null, null);
    }

    // Estate & Naming panel (two-column right).
    const eGrid = $("#configEstateGrid");
    if (eGrid) {
      clear(eGrid);
      function evRow(key, val) {
        eGrid.appendChild(el("span", "cfg-key", key));
        const cell = el("span", "cfg-val");
        cell.appendChild(el("span", val != null ? "cfg-val-chip" : "cfg-val-na", val != null ? String(val) : "n/a"));
        eGrid.appendChild(cell);
      }
      evRow("Tool namespacing", null);
      evRow("Auto-bootstrap", null);
      evRow("Monitoring layers", null);
      evRow("Depth-dial default", null);
      // LatticeLib / FDC metadata from /api/lexicon.
      if (lex) {
        evRow("LatticeLib version", lex.latticeVersion);
        evRow("FDC available", lex.fdcAvailable ? "yes" : "no");
        evRow("FDC data version", lex.fdcDataVersion);
      }
    }

    // ARIA Grammar collapsible section.
    const lexDiv = $("#configLexicon");
    if (lexDiv && lex) {
      clear(lexDiv);
      const addRow = function (key, val) {
        lexDiv.appendChild(el("span", "cfg-key", key));
        const cell = el("span", "cfg-val");
        cell.appendChild(el("span", "cfg-val-chip", String(val)));
        lexDiv.appendChild(cell);
      };
      addRow("Nouns", lex.nouns.join(", "));
      addRow("Verbs", lex.verbs.join(", "));
      addRow("Adjectives", lex.adjectives.join(", "));
      addRow("Noun count", lex.nouns.length);
      addRow("Verb count", lex.verbs.length);
    }

    // Capabilities grid.
    const capsGrid = $("#configCapsGrid");
    if (capsGrid) {
      clear(capsGrid);
      const caps = s && s.capabilities && s.capabilities.length ? s.capabilities : [];
      if (!caps.length) {
        capsGrid.appendChild(el("div", "empty", "no NeuronKit capabilities reported"));
      } else {
        caps.forEach(function (name) {
          const item = el("div", "cap-item");
          item.appendChild(el("span", "cap-led on"));
          item.appendChild(document.createTextNode(name));
          capsGrid.appendChild(item);
        });
      }
    }
  }

  // =========================================================================
  // PERF HEALTH — daily performance-health indicator with trend (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md)
  // =========================================================================
  //
  // Sources audit-derived timing samples from /api/perf-health.
  // Values are written by EstatePerformanceHealthDuty on a 24 h cadence.
  // Boundary (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md): display only — no alerting, no general query surface.
  async function renderPerfHealth() {
    const container = $("#perfHealthContent");
    if (!container) return;
    clear(container);

    // Fetch perf-health data from the stats-store endpoint.
    let data = null;
    try { data = await getJSON("/api/perf-health"); } catch (e) {
      container.appendChild(el("div", "empty", "perf-health data unreachable — " + e.message));
      return;
    }

    if (data.pending) {
      container.appendChild(el("div", "empty", "perf-health data pending — manager not started"));
      return;
    }

    const s = data.latestSample;

    // Row 1: summary metric cards (key indicators from the latest sample).
    const cardRow = el("div", "cards");
    const fmtMs = (v) => v != null ? v.toFixed(1) : "—";
    cardRow.appendChild(metricCard("Ingest p50", fmtMs(s && s.ingestP50Ms), "ms", null));
    cardRow.appendChild(metricCard("Ingest p95", fmtMs(s && s.ingestP95Ms), "ms", null));
    cardRow.appendChild(metricCard("Trend points", String(data.trend.length), null,
                                    data.trend.length > 0 ? "blue" : null));
    cardRow.appendChild(metricCard("Sample count", fmtMs(s && s.ingestSampleCount), null, null));
    if (s) {
      cardRow.appendChild(metricCard("Last run", fmtRelative(s.ts), null, null));
    }
    container.appendChild(cardRow);

    // Row 2: detail panel — all 11 audit-derived metric fields for the latest sample.
    const detailPanel = el("div", "panel");
    panelHead(detailPanel, "Latest Sample",
              s ? "audit-derived · " + s.ts : "no samples yet");
    if (!s) {
      const note = el("div", "empty");
      note.style.marginTop = "12px";
      note.textContent = "No audit-derived samples — EstatePerformanceHealthDuty has not run yet (24 h cadence).";
      detailPanel.appendChild(note);
    } else {
      // Two-column key/value grid mirroring the Configuration panel layout.
      const grid = el("div", "cfg-kvgrid");
      grid.style.marginTop = "10px";
      [
        ["Ingest p50",           s.ingestP50Ms,         "ms"],
        ["Ingest p95",           s.ingestP95Ms,         "ms"],
        ["Cycle vector p50",     s.cycleVectorP50Ms,    "ms"],
        ["Cycle vector p95",     s.cycleVectorP95Ms,    "ms"],
        ["Cycle novel p50",      s.cycleNovelP50Ms,     "ms"],
        ["Cycle novel p95",      s.cycleNovelP95Ms,     "ms"],
        ["Cycle novel unbounded",s.cycleNovelUnbounded, ""],
        ["Cycle dreamt p50",     s.cycleDreamtP50Ms,    "ms"],
        ["Cycle dreamt p95",     s.cycleDreamtP95Ms,    "ms"],
        ["Cycle dreamt unbounded",s.cycleDreamtUnbounded,""],
        ["Ingest sample count",  s.ingestSampleCount,   ""],
      ].forEach(function (row) {
        const key = row[0], val = row[1], unit = row[2];
        grid.appendChild(el("span", "cfg-key", key));
        const cell = el("span", "cfg-val");
        const display = val != null
          ? val.toFixed(1) + (unit ? " " + unit : "")
          : "n/a";
        cell.appendChild(el("span", val != null ? "cfg-val-chip" : "cfg-val-na", display));
        grid.appendChild(cell);
      });
      detailPanel.appendChild(grid);
    }
    container.appendChild(detailPanel);

    // Row 3: ingest-p50 trend table — one row per daily duty run, oldest first.
    const trendPanel = el("div", "panel");
    panelHead(trendPanel, "Ingest p50 Trend",
              data.trend.length + " samples · audit-derived · oldest first");
    if (data.trend.length === 0) {
      const note = el("div", "empty");
      note.style.marginTop = "12px";
      note.textContent = "No trend data yet — samples accumulate at the daily duty cadence (one per estate per day).";
      trendPanel.appendChild(note);
    } else {
      const tbl = el("table", "dtable");
      tbl.style.marginTop = "12px";
      const thead = el("thead");
      const hrow = el("tr");
      ["Timestamp", "Ingest p50 (ms)"].forEach(function (h) {
        const th = el("th"); th.textContent = h; hrow.appendChild(th);
      });
      thead.appendChild(hrow);
      tbl.appendChild(thead);

      const tbody = el("tbody");
      data.trend.forEach(function (pt) {
        const tr = el("tr");
        // Timestamp column: monospace, ISO-8601
        const tdTs = el("td");
        tdTs.style.fontFamily = "var(--font-m)";
        tdTs.style.fontSize = "12px";
        tdTs.textContent = pt.ts;
        tr.appendChild(tdTs);
        // Value column: right-aligned, tabular numerics
        const tdVal = el("td");
        tdVal.style.textAlign = "right";
        tdVal.style.fontFamily = "var(--font-m)";
        tdVal.style.fontVariantNumeric = "tabular-nums";
        tdVal.textContent = pt.ingestP50Ms.toFixed(1);
        tr.appendChild(tdVal);
        tbody.appendChild(tr);
      });
      tbl.appendChild(tbody);
      trendPanel.appendChild(tbl);
    }
    container.appendChild(trendPanel);
  }

  // =========================================================================
  // TOPOLOGY VIEWS
  // =========================================================================

  // The topology views the switcher chooses between, in the picker's order: b, the
  // estate atlas, then a, the area map. Each gets its own markup and the same two
  // helpers: the page's GET helper and the live events of the page's one
  // EventSource (started if it is neither running nor paused), each parsed once.
  const topoFetchJSON = (path, signal) => getJSON(path, { signal });
  const topoOnEvent = (handler) => {
    if (!sse && !ssePaused) startSSE();
    if (!sse) return () => {};
    const source = sse;
    const listener = (m) => { let ev; try { ev = JSON.parse(m.data); } catch (_) { return; } handler(ev); };
    source.addEventListener("message", listener);
    return () => source.removeEventListener("message", listener);
  };
  const TOPO_VIEWS = [
    topologyBView({ atlasView, root: $("#atlasRoot"), fetchJSON: topoFetchJSON, onEvent: topoOnEvent }),
    topologyAView({ areaView, root: $("#areaRoot"), fetchJSON: topoFetchJSON, onEvent: topoOnEvent }),
  ];
  const topoViews = topologyViewSwitcher(TOPO_VIEWS);
  const topoViewEntry = topologyViewEntry({
    $: $, views: TOPO_VIEWS, switcher: topoViews,
    fetchConfig: () => getJSON("/api/config"), defaultView: topologyDefaultView,
  });

  // =========================================================================
  // VIEW ROUTER
  // =========================================================================

  const RENDER = {
    overview:      renderOverview,
    resources:     renderResources,
    connects:      renderConnects,
    estates:       renderEstates,
    pipeline:      renderPipeline,
    activity:      renderActivity,
    topology:      topoViewEntry.enter,
    lexicon:       renderLexicon,
    lattice:       renderLattice,
    configuration: renderConfiguration,
    "perf-health": renderPerfHealth,
  };

  function show(view) {
    $$(".navitem").forEach((b) => b.classList.toggle("on", b.dataset.view === view));
    $$(".view").forEach((s) => {
      s.classList.toggle("on", s.dataset.view === view);
    });
    if (view !== "activity") stopSSE();
    if (view !== "topology") topoViews.teardown();
    (RENDER[view] || function () {})();
  }

  // =========================================================================
  // WIRING
  // =========================================================================

  document.addEventListener("DOMContentLoaded", function () {
    // Theme toggle: flips html[data-theme] and persists. The inline head
    // script applies the stored value pre-paint; this is the runtime flip.
    $("#themeToggle").addEventListener("click", function () {
      var root = document.documentElement;
      var light = root.getAttribute("data-theme") !== "light";
      if (light) root.setAttribute("data-theme", "light");
      else root.removeAttribute("data-theme");
      try { localStorage.setItem("mootmgr-theme", light ? "light" : "dark"); } catch (e) {}
    });

    $$(".navitem").forEach((b) => b.addEventListener("click", () => show(b.dataset.view)));
    $("#activityFilter").addEventListener("input", paintActivity);

    $$(".chiprow button").forEach(function (btn) {
      btn.setAttribute("aria-pressed", btn.classList.contains("active") ? "true" : "false");
      btn.addEventListener("click", function () {
        kindFilter = this.dataset.kind || null;
        $$(".chiprow button").forEach(function (b) {
          b.classList.toggle("chip-on", b === btn);
          b.classList.toggle("active", b === btn);
          b.setAttribute("aria-pressed", b === btn ? "true" : "false");
        });
        paintActivity();
      });
    });
    const allChip = $(".chiprow button[data-kind='']");
    if (allChip) { allChip.classList.add("chip-on"); allChip.setAttribute("aria-pressed", "true"); }

    $("#ssePauseBtn").addEventListener("click", function () {
      ssePaused = !ssePaused;
      this.textContent = ssePaused ? "Resume live tail" : "Pause live tail";
      if (ssePaused) stopSSE(); else startSSE();
    });
    $("#pipelineEstate").addEventListener("change", renderPipeline);
    // Daemon lane connect panel: its control POSTs run only on these two buttons.
    // The connection line reads moot-mgr's own check through GET /api/lane.
    const lane = lanePanel($);
    $$("input[name='laneMode']").forEach((r) => r.addEventListener("change", lane.showMode));
    $("#laneSubmit").addEventListener("click", lane.submit);
    $("#laneCheck").addEventListener("click", lane.check);
    const connection = laneConnection($, lane.replyText);
    connection.start();
    // Hosted estates panel: one gated GET /api/lane/hosted-estates per button press,
    // with the typed control token.
    // Estate setup: Refresh, the 2-second migration poll and each action's POST,
    // all with the typed control token. The daemon's reason codes read through
    // lanePanel's replyText.
    estateSetupPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }));
    // Review Center: Refresh, each mode's Open and each review write's POST, with
    // the typed control token. Its reason codes read through lanePanel's replyText.
    reviewCenterPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }));
    // LAN control, Obsidian sync and Transfer: Refresh and each action's POST, with
    // the typed control token (Transfer also polls a submitted job every 2 s while
    // its panel is open). Their reason codes read through lanePanel's replyText.
    lanControlPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }));
    obsidianSyncPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }));
    transferPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }));
    // Service control: Refresh, Start and the confirmed Stop, with the typed
    // control token. A read that says the daemon is running refreshes the
    // connection line.
    serviceControlPanel($, laneCall(lane.token, lane.replyText),
      (code) => lane.replyText(502, { state: "refused", error: code }), connection);
    const hosted = hostedEstatesPanel($, laneCall(lane.token, lane.replyText));
    $("#hostedRefresh").addEventListener("click", hosted.refresh);
    // Recall, Contradictions, Fact review and Proposal review: each gated call runs
    // only on its own button, with the typed control token.
    const recall = recallPanel($, laneCall(lane.token, lane.replyText));
    $("#recallSearch").addEventListener("click", () => recall.search($("#recallQuery").value));
    const contradictions = contradictionsPanel($, laneCall(lane.token, lane.replyText));
    $("#contradictionsRefresh").addEventListener("click", contradictions.refresh);
    const facts = factReviewPanel($, laneCall(lane.token, lane.replyText));
    $("#factReviewRefresh").addEventListener("click", facts.refresh);
    $("#factApproveChecked").addEventListener("click", facts.approveChecked);
    $("#factRejectChecked").addEventListener("click", facts.rejectChecked);
    const proposals = proposalReviewPanel($, laneCall(lane.token, lane.replyText));
    $("#proposalReviewRefresh").addEventListener("click", proposals.refresh);
    $("#proposalApproveChecked").addEventListener("click", proposals.approveChecked);
    $("#proposalRejectChecked").addEventListener("click", proposals.rejectChecked);

    // Topology view picker and its Make-default button, both hidden while there is
    // one view. Make default stores the shown view with the typed control token.
    topoViewEntry.fillPicker();
    topologyMakeDefault($, TOPO_VIEWS, topoViews, laneCall(lane.token, lane.replyText));

    show("overview");
    // Refresh the Overview on a slow cadence — top-bar stays current without hammering the store.
    setInterval(function () {
      const active = $(".view.on");
      if (active && active.dataset.view === "overview") renderOverview();
    }, 5000);
  });
})();
