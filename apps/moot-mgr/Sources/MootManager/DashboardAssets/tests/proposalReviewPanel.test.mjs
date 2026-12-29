import test from "node:test";
import assert from "node:assert/strict";
import { loadPanel, plain } from "./panelTestSupport.mjs";

test("proposal panel configures the shared review list with proposal routes and decisions", () => {
  let config;
  const $ = () => {};
  const call = {};
  const sentinel = { refresh() {} };
  const context = loadPanel("proposalReviewPanel", {
    reviewListPanel: (actual$, actualCall, actualConfig) => {
      assert.equal(actual$, $);
      assert.equal(actualCall, call);
      config = actualConfig;
      return sentinel;
    },
  });
  assert.equal(context.proposalReviewPanel($, call), sentinel);
  assert.equal(config.listPath, "/api/lane/proposals");
  assert.equal(config.reviewPath, "/api/lane/proposals/review");
  assert.equal(config.approve, "accept");
  assert.equal(config.reject, "reject");
  const edges = [{ id: "e1", kind: "related", fromId: "a", toId: "b" }];
  assert.deepEqual(plain(config.rowsOf({ edges })), edges);
  assert.equal(typeof config.noteOf, "function");
  assert.equal(config.noteOf, context.proposalListNote);
});

test("proposal list notes partial results and says nothing when complete", () => {
  const { proposalListNote } = loadPanel("proposalReviewPanel");
  assert.match(proposalListNote({ complete: false }), /partial/i);
  assert.equal(proposalListNote({ complete: true }), "");
});

test("proposal cells name the kind and endpoints or a dash", () => {
  const { proposalCells } = loadPanel("proposalReviewPanel");
  assert.deepEqual(plain(proposalCells({ kind: "related", fromId: "a", toId: "b" })), ["related", "a", "b"]);
  assert.deepEqual(plain(proposalCells({ kind: "contradicts" })), ["contradicts", "-", "-"]);
});
