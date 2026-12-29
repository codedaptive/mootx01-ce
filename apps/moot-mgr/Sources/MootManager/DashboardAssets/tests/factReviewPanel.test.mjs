import test from "node:test";
import assert from "node:assert/strict";
import { loadPanel, plain } from "./panelTestSupport.mjs";

test("fact panel configures the shared review list with fact routes and decisions", () => {
  let config;
  const $ = () => {};
  const call = {};
  const sentinel = { refresh() {} };
  const context = loadPanel("factReviewPanel", {
    reviewListPanel: (actual$, actualCall, actualConfig) => {
      assert.equal(actual$, $);
      assert.equal(actualCall, call);
      config = actualConfig;
      return sentinel;
    },
  });
  assert.equal(context.factReviewPanel($, call), sentinel);
  assert.equal(config.listPath, "/api/lane/facts");
  assert.equal(config.reviewPath, "/api/lane/facts/review");
  assert.equal(config.approve, "accept");
  assert.equal(config.reject, "decline");
  const facts = [{ id: "f1", subject: "bird", predicate: "color", object: "red" }];
  assert.deepEqual(plain(config.rowsOf({ facts })), facts);
});

test("fact cells contain subject predicate and object", () => {
  const { factCells } = loadPanel("factReviewPanel");
  assert.deepEqual(plain(factCells({ subject: "bird", predicate: "color", object: "red" })), ["bird", "color", "red"]);
});

test("fact list notes partial results and says nothing when complete", () => {
  const { factListNote } = loadPanel("factReviewPanel");
  assert.match(factListNote({ complete: false }), /partial/i);
  assert.equal(factListNote({ complete: true }), "");
});
