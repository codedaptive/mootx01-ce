// modules/hostedEstatesPanel.js: the Daemon lane view's Hosted estates panel
// (MOOT_MGR SPEC §17 feature 3). gen_static_assets.sh and rust/build.rs compose
// it into the served /app.js after laneCall.js, in the order app.parts lists;
// app.js calls hostedEstatesPanel($, laneCall(...)) and wires refresh to
// #hostedRefresh.
//
// It reads GET /api/lane/hosted-estates only when the button is pressed. The
// daemon's strings reach the page through textContent only, never as markup.
function hostedEstatesPanel($, call) {
  function cell(row, text) {
    const td = document.createElement("td");
    td.textContent = text;
    row.appendChild(td);
    return td;
  }

  function estateRow(estate) {
    const row = document.createElement("tr");
    const name = cell(row, estate.estateName);
    if (estate.isDefault) {
      const badge = document.createElement("span");
      badge.className = "hosted-default";
      badge.textContent = "Default";
      name.append(" ", badge);
    }
    cell(row, estate.mountState);
    cell(row, estate.dutyState);
    cell(row, estate.backend);
    return row;
  }

  function render(estates) {
    const body = $("#hostedEstatesList tbody");
    body.replaceChildren(...estates.map(estateRow));
    $("#hostedEstatesList").hidden = estates.length === 0;
    $("#hostedResult").textContent = estates.length === 0
      ? "The daemon serves no estates."
      : estates.length + (estates.length === 1 ? " estate." : " estates.");
  }

  async function refresh() {
    const button = $("#hostedRefresh");
    button.disabled = true;
    $("#hostedResult").textContent = "Contacting moot-mgr…";
    try {
      const reply = await call.get("/api/lane/hosted-estates");
      // A failed refresh clears the rows so no earlier listing reads as current.
      render(reply.ok ? reply.data.estates : []);
      if (!reply.ok) $("#hostedResult").textContent = reply.text;
    } finally {
      button.disabled = false;
    }
  }

  return { refresh: refresh };
}
