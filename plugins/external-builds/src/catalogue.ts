import type { BuildSource } from "$lib/plugin-api";

export function filterBuilds(builds: BuildSource[], query: string): BuildSource[] {
  const terms = query.toLocaleLowerCase().trim().split(/\s+/);
  return builds.filter((b) => terms.every((term) => `${b.title} ${b.author}`.toLocaleLowerCase().includes(term)));
}

export function manualBuild(source: string, raw: string): BuildSource {
  let u: URL;
  try { u = new URL(raw.trim()); }
  catch { throw new Error("source_invalid_url"); }
  if (u.protocol !== "https:" || u.username || u.password || u.port || u.search) throw new Error("source_invalid_url");
  const paths: Record<string, RegExp> = {
    maxroll: /^\/poe2\/(?:build-guides|planner)\/[a-zA-Z0-9_-]{1,180}\/?$/,
    mobalytics: /^\/poe-2\/builds\/[a-zA-Z0-9_-]{1,180}\/?$/,
    ninja: /^\/poe2\/profile\/[^/]+\/[a-z0-9-]+\/character\/[^/]+\/?$/,
  };
  const hosts: Record<string, string> = { maxroll: "maxroll.gg", mobalytics: "mobalytics.gg", ninja: "poe.ninja" };
  if (u.hostname !== hosts[source] || !paths[source]?.test(u.pathname)) throw new Error("source_invalid_guide");
  u.hash = "";
  return { title: decodeURIComponent(u.pathname.split("/").filter(Boolean).at(-1)!).replaceAll("-", " "), author: u.hostname, url: u.href, buildUrl: u.href, catalogue: u.href };
}
