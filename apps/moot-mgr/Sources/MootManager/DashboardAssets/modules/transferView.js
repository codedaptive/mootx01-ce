// modules/transferView.js: what the Transfer panel shows (MOOT_MGR SPEC §17
// feature 9). gen_static_assets.sh and rust/build.rs compose it into the served
// /app.js before transferPanel.js, in the order app.parts lists; transferPanel.js
// calls it once and renders through what it returns.
//
// transferView(reasonText) returns { button, field, scopeOption, outcomeText,
// planNodes, jobNodes }: button(text, onClick) makes an action button;
// field(tag, name, text) makes an input or select; scopeOption(scope)
// is one row of GET /api/lane/transfer/export-scopes; outcomeText(verb, data) is
// the line for a write reply; planNodes(plan, text, run) shows one direction's
// plan, with its execute button when the daemon permits it; jobNodes(job, act,
// confirming) shows the tracked job, or the confirm step for Cancel job. Plan and scope tokens are
// never shown, and a reply's path is never read. reasonText(code) is lanePanel's
// text for a daemon reason code; the raw code is never shown. The daemon's
// strings reach the page through textContent only, never as markup.
function transferView(reasonText) {
  const ACTION_TEXT = {
    "import-source": "Import source", "import-plan": "Import plan", "import-execute": "Import",
    "export-destination": "Export destination", "export-plan": "Export plan", "export-execute": "Export",
    "job-cancel": "Cancel job",
  };
  const OUTCOME_TEXT = { planned: "ready", submitted: "started", notFound: "no such job", alreadyComplete: "the job had already finished" };
  const STAGE_TEXT = { beforeCommit: "before commit", duringCommit: "during commit", afterCommit: "after commit" };

  function label(table, value) {
    return Object.hasOwn(table, value) ? table[value] : String(value);
  }

  function node(tag, text) {
    const element = document.createElement(tag);
    element.textContent = text;
    return element;
  }

  function button(text, onClick) {
    const element = node("button", text);
    element.className = "btn";
    element.type = "button";
    element.addEventListener("click", onClick);
    return element;
  }

  function field(tag, name, text) {
    const element = document.createElement(tag);
    element.className = "filter";
    element.name = name;
    element.ariaLabel = text;
    if (tag === "input") {
      element.type = "text";
      element.placeholder = text;
    }
    return element;
  }

  function scopeOption(scope) {
    const option = node("option", scope.candidateCount + " records" + (typeof scope.description === "string" ? ": " + scope.description : ""));
    option.value = scope.scopeToken;
    return option;
  }

  function countsText(counts) {
    return counts.transferred + " transferred, " + counts.skipped + " skipped, " + counts.conflicted + " conflicted, "
      + counts.excluded + " excluded, " + counts.failed + " failed.";
  }

  function detailParts(data) {
    const parts = [];
    if (typeof data.format === "string") parts.push("Format: " + data.format + (data.recognized ? ", recognized." : ", not recognized."));
    if (typeof data.stage === "string") parts.push("Stage: " + label(STAGE_TEXT, data.stage) + ".");
    if (data.partial) parts.push("Partial: only some records were written.");
    if (data.counts) parts.push(countsText(data.counts));
    if (typeof data.reason === "string") parts.push(reasonText(data.reason));
    return parts;
  }

  // A reply with no outcome is the envelope only: the action was still sent.
  function outcomeText(verb, data) {
    let text = label(ACTION_TEXT, verb);
    if (typeof data.outcome === "string") text += ": " + label(OUTCOME_TEXT, data.outcome);
    return [text + ".", ...detailParts(data)].join(" ");
  }

  // The plan's token stays with the panel; run sends it.
  function planNodes(plan, text, run) {
    if (!plan) return [];
    const lines = [
      "Format: " + plan.format + (plan.recognized ? ", recognized." : ", not recognized."),
      plan.candidateCount + " candidates: " + plan.conflictCount + " conflicts, " + plan.invalidCount + " invalid, "
        + plan.policyExclusionCount + " excluded by policy. About " + plan.estimatedTransferCount + " will transfer.",
    ];
    const nodes = lines.map(line => node("p", line));
    nodes.push(plan.executionPermitted ? button(text, run) : node("p", "The daemon does not permit running this plan."));
    return nodes;
  }

  function stateNodes(reply) {
    if (!reply) return [node("p", "Job submitted; its status follows.")];
    if (!reply.ok) return [node("p", reply.text)];
    const data = reply.data;
    if (data.outcome === "notFound") return [node("p", "The daemon no longer knows this job.")];
    if (data.outcome !== "status" || !data.job) {
      return [node("p", ["The job's status could not be read.", ...detailParts(data)].join(" "))];
    }
    const job = data.job;
    let text = "Job " + job.state + ".";
    if (typeof job.processed === "number") text += " " + job.processed + " of " + job.total + " records processed.";
    const nodes = [node("p", [text, ...detailParts(job)].join(" "))];
    // The receipt is the one line the user may need to copy.
    if (typeof job.receipt === "string") {
      const receipt = node("span", job.receipt);
      receipt.style.userSelect = "text";
      const line = node("p", "Receipt: ");
      line.appendChild(receipt);
      nodes.push(line);
    }
    return nodes;
  }

  // Cancel job sends nothing until Confirm: this names what it does.
  function jobNodes(job, act, confirming) {
    if (!job) return [];
    const nodes = stateNodes(job.reply);
    if (!job.active) return nodes;
    if (confirming) {
      return [...nodes, node("p", "Cancel this job? Records already written may stay."),
        button("Confirm", act.confirmCancel), button("Back", act.back)];
    }
    return [...nodes, button("Cancel job", act.cancelJob)];
  }

  return { button, field, scopeOption, outcomeText, planNodes, jobNodes };
}
