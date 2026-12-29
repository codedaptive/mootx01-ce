// modules/estateSetupView.js: what the Estate setup panel shows for one estate
// state (MOOT_MGR SPEC §17 feature 2). gen_static_assets.sh and rust/build.rs
// compose it into the served /app.js before estateSetupPanel.js, in the order
// app.parts lists; estateSetupPanel.js calls it on every render.
//
// estateSetupView(data, act, reasonText, confirming) returns { lines, actions }:
// the status lines (plain strings) and the action nodes. data is the reply of
// GET /api/lane/estate; act holds the panel's handlers; reasonText(code) is
// lanePanel's text for a daemon reason code; confirming is the recovery choice
// awaiting confirmation, or null. The daemon's strings reach the page through
// textContent only, never as markup.
function estateSetupView(data, act, reasonText, confirming) {
  // The daemon lists this id for a slot with no estate; it is never offered.
  const PLACEHOLDER_ID = "00000000-0000-0000-0000-000000000000";

  function button(label, onClick) {
    const node = document.createElement("button");
    node.className = "btn";
    node.type = "button";
    node.textContent = label;
    node.addEventListener("click", onClick);
    return node;
  }

  function reasonLines(reason) {
    return typeof reason === "string" ? [reasonText(reason)] : [];
  }

  function diagnosisLines(diagnosis) {
    return typeof diagnosis === "string" ? ["Diagnosis: " + diagnosis] : [];
  }

  function needsCreation() {
    const name = document.createElement("input");
    name.className = "filter";
    name.type = "text";
    name.placeholder = "New estate name";
    name.ariaLabel = "New estate name";
    return {
      lines: ["The daemon has no estate yet. Name one to create it."],
      actions: [name, button("Create", () => act.create(name.value))],
    };
  }

  function chooseExisting() {
    const estates = (data.estates ?? []).filter(estate => String(estate.id).toLowerCase() !== PLACEHOLDER_ID);
    return {
      lines: ["Choose the estate to open."],
      actions: estates.map(estate => button("Open " + estate.name, () => act.open(estate.id))),
    };
  }

  function ready() {
    const estate = data.receipt.estate;
    return {
      lines: ["Estate ready: " + estate.name, "ID: " + estate.id, "Schema version " + estate.schemaVersion],
      actions: [],
    };
  }

  function migrationRequired() {
    const plan = data.plan;
    return {
      lines: [
        "Migration required: schema version " + plan.sourceVersion + " to " + plan.targetVersion + ".",
        "Expected effect: " + plan.expectedEffect,
      ],
      actions: [button("Migrate", () => act.migrate(plan.id))],
    };
  }

  function migrating() {
    const progress = data.progress;
    return {
      lines: ["Migrating: " + progress.completedUnits + " of " + progress.totalUnits + " units done."],
      actions: [button("Cancel migration", () => act.cancel(progress.operationId))],
    };
  }

  function recovery(heading) {
    return () => ({
      lines: [heading, ...diagnosisLines(data.diagnosis)],
      actions: (data.choices ?? []).map(choice => button("Recover: " + choice.title, () => act.recover(choice))),
    });
  }

  function refused(heading) {
    return () => ({ lines: [heading, ...reasonLines(data.reason)], actions: [] });
  }

  function cancelled() {
    return {
      lines: ["The migration was cancelled. " + (data.resumable ? "It can be resumed." : "It cannot be resumed.")],
      actions: [],
    };
  }

  // Recovery sends nothing until Confirm: this view names what the choice does.
  function confirm(choice) {
    const lines = ["Recover: " + choice.title, choice.consequence];
    if (choice.isDestructive) lines.push("This cannot be undone.");
    return { lines, actions: [button("Confirm", () => act.confirm(choice)), button("Back", act.back)] };
  }

  const views = {
    checking: () => ({ lines: ["Checking the estate…"], actions: [] }),
    needsCreation, chooseExisting, ready, migrationRequired, migrating, cancelled,
    corrupt: recovery("The estate is damaged."),
    missingKey: recovery("The estate's key is missing."),
    incompatible: refused("The estate is not compatible with this daemon."),
    blocked: refused("The daemon blocked estate setup."),
  };
  if (confirming) return confirm(confirming);
  if (Object.hasOwn(views, data.state)) return views[data.state]();
  return { lines: ["The daemon reported an estate state moot-mgr does not know (" + data.state + ")."], actions: [] };
}
