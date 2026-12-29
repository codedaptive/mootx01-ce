import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const modules = process.env.MOOT_PAGE_MODULES ?? fileURLToPath(new URL("../modules", import.meta.url));
const source = readFileSync(resolve(modules, "laneCall.js"), "utf8");

function setup(fetch, token = "secret-token") {
  const calls = [];
  const context = vm.createContext({ fetch });
  vm.runInContext(source, context);
  const call = context.laneCall(() => token, (...args) => {
    calls.push(structuredClone(args));
    return "reply marker";
  });
  return { call, replies: calls };
}

function response(status, data) {
  return { status, text: async () => JSON.stringify(data) };
}

test("empty token refuses without fetching", async () => {
  let fetches = 0;
  const { call } = setup(async () => { fetches++; }, "");
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), {
    ok: false, text: "Enter moot-mgr's control token first.",
  });
  assert.equal(fetches, 0);
});

test("token request uses one GET with exact headers and no cache", async () => {
  const requests = [];
  const { call } = setup(async (...args) => {
    requests.push(structuredClone(args));
    return response(200, { value: 7 });
  });
  await call.get("/api/lane/example");
  assert.deepEqual(requests, [["/api/lane/example", {
    method: "GET", cache: "no-store",
    headers: { Accept: "application/json", Authorization: "Bearer secret-token" },
  }]]);
});

test("POST sends one authenticated JSON request without caching", async () => {
  const requests = [];
  const { call } = setup(async (...args) => {
    requests.push(structuredClone(args));
    return response(200, { ok: true });
  });
  await call.post("/api/lane/facts/review", { id: "fact-1", decision: "accept", note: "A \"quoted\" note" });
  assert.deepEqual(requests, [["/api/lane/facts/review", {
    method: "POST", cache: "no-store",
    headers: {
      Accept: "application/json", Authorization: "Bearer secret-token", "Content-Type": "application/json",
    },
    body: '{"id":"fact-1","decision":"accept","note":"A \\\"quoted\\\" note"}',
  }]]);
});

test("POST without a token refuses without fetching", async () => {
  let fetches = 0;
  const { call, replies } = setup(async () => { fetches++; }, "");
  assert.deepEqual(structuredClone(await call.post("/api/lane/facts/review", { id: "fact-1" })), {
    ok: false, text: "Enter moot-mgr's control token first.",
  });
  assert.equal(fetches, 0);
  assert.deepEqual(replies, []);
});

test("POST forwards a tool refusal code to replyText", async () => {
  const { call, replies } = setup(async () => response(502, {
    error: "tool_refused", refusal: "not_in_scope",
  }));
  assert.deepEqual(structuredClone(await call.post("/api/lane/facts/review", { id: "fact-1" })), {
    ok: false, text: "reply marker",
  });
  assert.deepEqual(replies, [[502, {
    state: "refused", error: "tool_refused", retryAfterSeconds: undefined, refusal: "not_in_scope",
  }]]);
});

test("200 JSON returns its data", async () => {
  const { call } = setup(async () => response(200, { estates: [{ name: "Oak" }] }));
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), {
    ok: true, data: { estates: [{ name: "Oak" }] },
  });
});

test("401 delegates to replyText without a reply", async () => {
  const { call, replies } = setup(async () => response(401, { error: "unauthorized" }));
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), { ok: false, text: "reply marker" });
  assert.deepEqual(replies, [[401, null]]);
});

test("404 reports an unavailable port without replyText", async () => {
  const { call, replies } = setup(async () => response(404, { error: "missing" }));
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), {
    ok: false, text: "Not available on this port.",
  });
  assert.deepEqual(replies, []);
});

test("502 refusal without retry delay is passed to replyText", async () => {
  const { call, replies } = setup(async () => response(502, { error: "not_in_scope" }));
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), { ok: false, text: "reply marker" });
  assert.deepEqual(replies, [[502, { state: "refused", error: "not_in_scope", retryAfterSeconds: undefined }]]);
});

test("502 refusal preserves its retry delay", async () => {
  const { call, replies } = setup(async () => response(502, { error: "not_in_scope", retryAfterSeconds: 30 }));
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), { ok: false, text: "reply marker" });
  assert.deepEqual(replies, [[502, { state: "refused", error: "not_in_scope", retryAfterSeconds: 30 }]]);
});

test("fetch rejection reports moot-mgr did not answer", async () => {
  const { call } = setup(async () => { throw new Error("offline"); });
  assert.deepEqual(structuredClone(await call.get("/api/lane/example")), {
    ok: false, text: "moot-mgr did not answer. Check that it is still running.",
  });
});
