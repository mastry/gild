import { test } from "node:test";
import assert from "node:assert/strict";
import { gleamFileLanguage } from "../../src/gleamFiles.ts";

const base = {
  fileName: "/p/src/app.gleam",
  languageId: "plaintext",
  handleGleamFiles: false,
  gleamLanguageAvailable: false,
};

test("leaves non-.gleam files alone", () => {
  assert.equal(
    gleamFileLanguage({ ...base, fileName: "/p/src/app.gild", languageId: "gild", handleGleamFiles: true }),
    undefined,
  );
  assert.equal(gleamFileLanguage({ ...base, fileName: "/p/a.txt", handleGleamFiles: true }), undefined);
});

test("disabled: leaves .gleam files alone", () => {
  assert.equal(gleamFileLanguage(base), undefined);
  assert.equal(gleamFileLanguage({ ...base, languageId: "gleam", gleamLanguageAvailable: true }), undefined);
});

test("enabled: switches .gleam files to gild", () => {
  assert.equal(gleamFileLanguage({ ...base, handleGleamFiles: true }), "gild");
  assert.equal(gleamFileLanguage({ ...base, languageId: "gleam", handleGleamFiles: true }), "gild");
});

test("enabled: no change once already gild", () => {
  assert.equal(gleamFileLanguage({ ...base, languageId: "gild", handleGleamFiles: true }), undefined);
});

test("turned off: hands gild-tagged .gleam files back", () => {
  assert.equal(gleamFileLanguage({ ...base, languageId: "gild", gleamLanguageAvailable: true }), "gleam");
  assert.equal(gleamFileLanguage({ ...base, languageId: "gild" }), "plaintext");
});
