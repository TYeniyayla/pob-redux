import { test } from "node:test";
import { strict as assert } from "node:assert";
import { importSource, sourceAttribution, type BuildSource } from "./build-source";
import { ALLOWED, CORE } from "./ai/allowed";

const source: BuildSource = { title: "RF Chief League Start (Best)", author: "Pohx", url: "https://www.pohx.net/", catalogue: "https://www.pohx.net/", buildUrl: "https://pobb.in/cYgy70giDjbo" };

test("source reader is available to both assistant tool paths without enabling build replacement", () => {
  assert(ALLOWED.has("read_build_source"));
  assert(!CORE.has("read_build_source"));
  assert(!ALLOWED.has("load_build"));
  assert(!ALLOWED.has("source_host_set"));
});

test("import waits for the existing guarded load and only then carries attribution", async () => {
  const calls: string[] = [];
  let allow = false;
  const io = {
    exportCode: async (url: string) => { assert.equal(url, source.buildUrl); calls.push("export"); return "actual-export"; },
    inspect: async () => { calls.push("preview"); return { game: "poe1" }; },
    game: () => "poe1",
    load: async () => { calls.push("guarded load"); return allow; },
  };
  assert.equal(await importSource(source, undefined, io), null);
  assert.deepEqual(calls, ["export", "preview", "guarded load"]);
  allow = true;
  const provenance = await importSource(source, undefined, io);
  assert.deepEqual(provenance, source);
  assert(sourceAttribution(provenance!).includes(source.author));
  assert(sourceAttribution(provenance!).includes(source.catalogue));
  assert(sourceAttribution(provenance!).includes(source.buildUrl));
  assert.equal(sourceAttribution({ ...source, catalogue: source.buildUrl }).split(source.buildUrl).length, 2);
});

test("browser handoff is inspected before loading; wrong-game exports never reach the guard", async () => {
  let loads = 0;
  const io = {
    exportCode: async () => { throw new Error("browser handoff must not download"); },
    inspect: async (code: string) => { assert.equal(code, "pasted-export"); return { game: "poe2" }; },
    game: () => "poe1",
    load: async () => { loads++; return true; },
  };
  await assert.rejects(importSource(source, " pasted-export ", io), /source_wrong_game/);
  assert.equal(loads, 0);
});

test("the active game is rechecked after an asynchronous inspection", async () => {
  let game = "poe2";
  let loads = 0;
  await assert.rejects(importSource(source, "export", {
    exportCode: async () => "unused",
    inspect: async () => { game = "poe1"; return { game: "poe2" }; },
    game: () => game,
    load: async () => { loads++; return true; },
  }), /source_wrong_game/);
  assert.equal(loads, 0);
});

test("planner exports retain the guarded import and provenance without being treated as PoB codes", async () => {
  let allow = false;
  let loads = 0;
  const io = {
    exportCode: async () => ({ format: "planner" as const, value: "selected native export", game: "poe2" }),
    inspect: async () => { throw new Error("planner JSON is not a PoB code"); },
    game: () => "poe2",
    load: async () => { throw new Error("planner JSON must use the planner importer"); },
    loadPlanner: async () => { loads++; return allow; },
  };
  assert.equal(await importSource(source, undefined, io), null);
  allow = true;
  assert.deepEqual(await importSource(source, undefined, io), source);
  assert.equal(loads, 2);
  await assert.rejects(importSource(source, undefined, { ...io, game: () => "poe1" }), /source_wrong_game/);
  assert.equal(loads, 2);
});
