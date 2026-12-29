// modules/obsidianSyncView.js: what the Obsidian sync panel shows (MOOT_MGR SPEC
// §17 feature 8). gen_static_assets.sh and rust/build.rs compose it into the
// served /app.js before obsidianSyncPanel.js, in the order app.parts lists;
// obsidianSyncPanel.js calls it once and renders through what it returns.
//
// obsidianSyncView(reasonText) returns { lines, statusLines,
// authorizationLines, outcomeText, pathField, actions }: statusLines(data) and
// authorizationLines(data) are the lines for GET /api/lane/obsidian and
// /api/lane/obsidian/authorization; outcomeText(verb, data) is the line for a
// write reply; pathField() makes the vault path input; actions(path, act,
// confirming) builds the controls, or the confirm step for Disable.
// reasonText(code) is lanePanel's text for a daemon reason code; the raw code is
// never shown. A reply's vault path is never read; the daemon's strings reach
// the page through textContent only, never as markup.
function obsidianSyncView(reasonText) {
  const STATE_TEXT = { synchronizing: "syncing", needsRenewal: "needs renewal" };
  const ACTION_TEXT = {
    "select-vault": "Vault selection sent", enable: "Enable sent", disable: "Disable sent", retry: "Retry sent",
  };
  const OUTCOME_TEXT = { disabledOnly: "disabled, vault files kept", disabledAndRemoved: "disabled, vault files removed" };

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

  function lines(texts) {
    return texts.map(text => node("p", text));
  }

  function reasonLines(data) {
    return typeof data.reason === "string" ? [reasonText(data.reason)] : [];
  }

  function statusLines(data) {
    const out = ["Obsidian sync: " + label(STATE_TEXT, data.state) + "."];
    if (typeof data.pendingCount === "number") out.push(data.pendingCount + " of " + data.totalCount + " records left to sync.");
    if (typeof data.until === "string") out.push("Waiting until " + data.until + ".");
    if (typeof data.retryable === "boolean") out.push(data.retryable ? "It can be retried." : "It cannot be retried.");
    if (typeof data.checkpointAt === "string") {
      out.push("Last checkpoint " + data.checkpointAt + ": " + data.recordCount + " records.");
    }
    return [...out, ...reasonLines(data)];
  }

  function authorizationLines(data) {
    let text = "Vault access: " + label(STATE_TEXT, data.state);
    if (typeof data.displayName === "string") text += " (" + data.displayName + ")";
    return [text + ".", ...reasonLines(data)];
  }

  // A reply with no outcome is the envelope only: the action was still sent.
  function outcomeText(verb, data) {
    let text = label(ACTION_TEXT, verb);
    if (typeof data.outcome === "string") text += ": " + label(OUTCOME_TEXT, data.outcome);
    if (typeof data.displayName === "string") text += " (" + data.displayName + ")";
    return [text + ".", ...reasonLines(data)].join(" ");
  }

  function pathField() {
    const field = document.createElement("input");
    field.className = "filter";
    field.type = "text";
    field.name = "path";
    field.placeholder = "Vault folder path";
    field.ariaLabel = "Vault folder path";
    return field;
  }

  // Disable sends nothing until Confirm: this names what it does.
  function actions(path, act, confirming) {
    if (confirming) {
      return [
        node("p", "Disable Obsidian sync? The vault stops syncing until it is enabled again."),
        button("Confirm", act.confirm),
        button("Cancel", act.cancel),
      ];
    }
    return [
      path,
      button("Select vault", act.selectVault),
      button("Enable", act.enable),
      button("Disable", act.disable),
      button("Retry", act.retry),
    ];
  }

  return { lines, statusLines, authorizationLines, outcomeText, pathField, actions };
}
