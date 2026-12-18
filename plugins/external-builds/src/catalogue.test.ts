import { test } from "node:test";
import assert from "node:assert/strict";
import { filterBuilds, manualBuild } from "./catalogue";

const builds = [
  { title: "RF Chief League Start (Best)", author: "Pohx", url: "https://www.pohx.net/", catalogue: "https://www.pohx.net/", buildUrl: "https://pobb.in/cYgy70giDjbo" },
  { title: "3.19 · Elementalist · Lightning Conduit · Basic Starter", author: "Ruetoo", url: "https://gist.github.com/Quantrik/fa28c91162b907b74951d359b8aba307", catalogue: "Quantrik 3.19", buildUrl: "https://pobb.in/Ol4vcjp6bBun" },
];
test("catalogue filtering matches every term against title and credited author", () => {
  assert.equal(filterBuilds(builds, "rue LIGHTNING")[0], builds[1]);
  assert.equal(filterBuilds(builds, "pohx rf")[0], builds[0]);
  assert.deepEqual(filterBuilds(builds, "lightning pohx"), []);
  assert.equal(filterBuilds(builds, "").length, 2);
});

test("manual links stay within the chosen provider and PoE2", () => {
  assert.equal(manualBuild("mobalytics", "https://mobalytics.gg/poe-2/builds/fubgun-spear-deadeye").author, "mobalytics.gg");
  assert.equal(manualBuild("maxroll", "https://maxroll.gg/poe2/build-guides/lightning-arrow-deadeye").buildUrl, "https://maxroll.gg/poe2/build-guides/lightning-arrow-deadeye");
  for (const url of [
    "https://maxroll.gg.evil.org/poe2/planner/a", "https://user@maxroll.gg/poe2/planner/a",
    "http://maxroll.gg/poe2/planner/a", "https://maxroll.gg:444/poe2/planner/a",
    "https://maxroll.gg/poe/planner/a", "https://maxroll.gg/poe2/planner/a/extra",
    "https://maxroll.gg/poe2/planner/a?url=http://localhost", "https://mobalytics.gg/poe-2/builds/fubgun-spear-deadeye",
  ]) assert.throws(() => manualBuild("maxroll", url), Error, url);
});
