import assert from "node:assert/strict";
import test from "node:test";
import { validationMessage } from "../src/form.mjs";

test("requires a name", () => {
  assert.equal(validationMessage("  "), "Name is required");
});
