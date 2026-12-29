// modules/reviewCenterView.js: what the Review Center panel shows (MOOT_MGR SPEC
// §17 feature 6). gen_static_assets.sh and rust/build.rs compose it into the
// served /app.js before reviewCenterPanel.js, in the order app.parts lists;
// reviewCenterPanel.js calls it once and renders through what it returns.
//
// reviewCenterView(reasonText) returns { modes, session, receiptText }:
// modes(list, open) builds one row per review mode of GET /api/lane/review;
// session(reply, act, confirming) builds the nodes for a reply of
// GET /api/lane/review/session, or the confirm step when confirming is set;
// receiptText(receipt) is the line for a completion receipt. reasonText(code) is
// lanePanel's text for a daemon reason code; the raw code is never shown. The
// daemon's strings reach the page through textContent only, never as markup.
function reviewCenterView(reasonText) {
  const KIND_TEXT = { morning: "Morning", endOfDay: "End of day", weekly: "Weekly" };
  const STATUS_TEXT = { available: "available", due: "due", inProgress: "in progress", blocked: "blocked", completed: "completed" };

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

  function block(...children) {
    const element = document.createElement("div");
    element.append(...children);
    return element;
  }

  function receiptText(receipt) {
    return receipt.summary + " (completed " + receipt.completedAt + ").";
  }

  function modeRow(mode, open) {
    let text = label(KIND_TEXT, mode.kind) + ": " + label(STATUS_TEXT, mode.status) + ".";
    if (typeof mode.reason === "string") text += " " + reasonText(mode.reason);
    if (mode.receipt) text += " " + receiptText(mode.receipt);
    return block(node("p", text), button("Open", () => open(mode.kind)));
  }

  function modes(list, open) {
    return list.length ? list.map(mode => modeRow(mode, open)) : [node("p", "The daemon reported no review modes.")];
  }

  function sectionNodes(section) {
    return [node("h4", section.title), ...section.items.map(item => block(node("p", item.subject), node("p", item.detail)))];
  }

  function actionRow(action, act) {
    const text = action.expectedEffect + (action.isReversible ? "" : " This cannot be reversed.");
    const buttons = [button("Apply", () => act.apply(action))];
    if (action.reversalAvailable) buttons.push(button("Reverse", () => act.reverse(action)));
    return block(node("p", text), ...buttons);
  }

  function groupRow(group, act) {
    const text = "Duplicates: " + group.reason + " (" + group.recordIds.length + " records). Choose what to keep.";
    return block(node("p", text), ...group.choices.map(choice => button(choice.description, () => act.choose(group, choice))));
  }

  // Reverse and resolve-duplicate send nothing until Confirm: this names what would happen.
  function confirmNodes(confirming, act) {
    const lines = confirming.verb === "reverse"
      ? ["Reverse: " + confirming.action.expectedEffect]
      : ["Resolve duplicates: " + confirming.group.reason, "Keep: " + confirming.choice.description];
    return [...lines.map(text => node("p", text)), block(button("Confirm", act.confirm), button("Cancel", act.cancel))];
  }

  function sessionNodes(data, act) {
    const session = data.session;
    const status = session.completionStatus;
    const nodes = [
      node("p", label(KIND_TEXT, session.kind) + " review, generated " + session.generatedAt + ". Status: " + label(STATUS_TEXT, status.state) + "."),
    ];
    if (status.receipt) nodes.push(node("p", receiptText(status.receipt)));
    if (data.skippedCount > 0) {
      nodes.push(node("p", data.skippedCount + " items are not shown here: review them in the mootx01 app."));
    }
    nodes.push(...session.sections.flatMap(sectionNodes));
    nodes.push(...session.actions.map(action => actionRow(action, act)));
    nodes.push(...session.duplicateGroups.map(group => groupRow(group, act)));
    if (status.state !== "completed") nodes.push(block(button("Complete review", act.complete)));
    return nodes;
  }

  function session(reply, act, confirming) {
    if (confirming) return confirmNodes(confirming, act);
    if (reply.outcome === "blocked") return [node("p", "This review is blocked. " + reasonText(reply.reason))];
    if (reply.outcome === "session") return sessionNodes(reply, act);
    return [node("p", "The daemon sent a review reply moot-mgr does not know.")];
  }

  return { modes, session, receiptText };
}
