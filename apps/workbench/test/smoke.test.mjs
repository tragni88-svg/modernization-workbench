import test from "node:test";
import assert from "node:assert/strict";

// Phase 0 smoke test: proves the test runner is wired before any UI exists.
// Replace with real component tests when the first UI ticket lands.
test("test runner is wired", () => {
  assert.equal(typeof process.version, "string");
});
