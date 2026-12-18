// The only app module a plugin under plugins/ may import; `bun run check:plugins` enforces it.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "$lib/engine.svelte";
import { build } from "$lib/state/build.svelte";
import { chat } from "$lib/state/chat.svelte";
import { engine } from "$lib/engine.svelte";
import { importSource, type BuildSource, type SourcePreview } from "$lib/build-source";
import { sourceMessage } from "$lib/source-context";
import { m } from "$lib/paraglide/messages";
import { game, type Game } from "$lib/state/game.svelte";
import { pluginList, type PluginData, type PluginDef, type PluginFile, type PluginView } from "$lib/view-registry";

export { m };
export { default as Icon, type IconName } from "$lib/components/Icon.svelte";
export { default as Kbd } from "$lib/components/Kbd.svelte";
export { default as MoreMenu, type MenuItem } from "$lib/components/MoreMenu.svelte";
export { default as TreeCanvas, type TreeGraph, type TreeLayers } from "$lib/components/TreeCanvas.svelte";
export { DrawList, cssColor, type CircleShape, type EdgePass, type Rect, type RGBA, type SpriteOpts } from "$lib/tree/gl";
export type { Arc } from "$lib/tree/model";
export { LINE } from "$lib/tree/art";
export { readText as readClipboard, writeText as writeClipboard } from "@tauri-apps/plugin-clipboard-manager";
export { isTextField, keycaps, modKey, osKeys } from "$lib/keys";
export { moduleScope } from "$lib/state/module-scope.svelte";
export { scrollHint } from "$lib/scroll-hint";
export { formatDate } from "$lib/i18n/format";
export { openUrl };
export type { Game, PluginData, PluginDef, PluginFile, PluginView };
export type { BuildSource, SourcePreview };
export { sourceMessage };

/** Source preview has no engine calls; imports use the app's normal unsaved-work guard. */
export const externalBuild = {
  async preview(source: BuildSource, code?: string, variant?: string) {
    const result = await invoke<SourcePreview>("source_read", { source: code?.trim() || source.buildUrl, variant });
    if (result.game !== game.current) throw new Error("source_wrong_game");
    return result;
  },
  async import(source: BuildSource, preview: SourcePreview) {
    if (!preview.payload) throw new Error("source_choose_variant");
    const payload = preview.payload;
    const provenance = await importSource(source, undefined, {
      exportCode: async () => payload,
      inspect: (code) => invoke<{ game: Game }>("source_read", { source: code }),
      game: () => game.current,
      loadPlanner: async (json, title) => {
        if (!(await build.confirmReplace()) || game.current !== "poe2") return undefined;
        const r = await build.run(() => engine.importGameBuild(json, title));
        if (!r && build.error) throw new Error("source_import_failed");
        if (r) {
          build.view = "overview";
          const issues = [...r.warnings, ...r.missingPassives.map((name) => m.import_gb_unknown_passive({ name })), ...r.missingSkills.map((name) => m.import_gb_unknown_gem({ name }))];
          const passives = m.import_gb_passives_partial({ allocated: r.allocated, requested: r.requested });
          const gear = r.gearItems > 0 ? m.import_gb_gear({ count: r.gearItems }) : m.import_gb_no_gear();
          build.say(m.import_gb_summary({ passives, groups: r.skillGroups, gear, hints: r.gearHints ? m.import_gb_hints({ count: r.gearHints }) : "", issues: issues.length ? m.import_gb_issues({ count: issues.length }) : "" }));
        }
        return r;
      },
      load: async (code, title) => {
        build.error = null;
        const result = await build.loadCode(code, title);
        if (!result && build.error) throw new Error(String(build.error).includes("unrecognised version of the passive skill tree") ? "source_tree_version" : "source_import_failed");
        return result;
      },
    });
    if (provenance) build.provenance = provenance;
    return !!provenance;
  },
};

export function definePlugin(def: PluginDef): PluginDef {
  return def;
}

export const openBuild = {
  get loaded() {
    return build.loaded;
  },
  get blank() {
    return build.blank;
  },
  /** Changes whenever PoB recalculates the build. */
  get rev() {
    return build.rev;
  },
  get name(): string | null {
    return build.info?.name ?? null;
  },
};

export const currentGame = {
  get id(): Game {
    return game.current;
  },
};

export const assistant = {
  /** Opens the assistant with `prompt` in its input, for the user to send. */
  start(prompt: string) {
    chat.input = prompt;
    if (!chat.open) chat.toggle();
  },
};

export type LanStatus = {
  running: boolean;
  plugin: string | null;
  url: string | null;
  address: string | null;
  qrSvg: string | null;
  phones: number;
  paired: PairedPhone[];
  warnings: ("plain-http" | "public-network" | "address-changed")[];
};

export type PairedPhone = { id: string; name: string; paired: number; lastUsed: number };

/** Serves the plugin's `phone/` files to browsers on the local network; the app owns the server, its token and the read-only method list. */
export function lanServer(id: string) {
  return {
    start() {
      const all = pluginList().find((p) => p.id === id)?.data?.[game.current] ?? {};
      const files = Object.fromEntries(
        Object.entries(all)
          .filter(([rel]) => rel.startsWith("phone/"))
          .map(([rel, f]) => [rel.slice("phone/".length), f]),
      );
      return invoke<LanStatus>("lan_start", { plugin: id, files });
    },
    stop: () => invoke<LanStatus>("lan_stop"),
    status: () => invoke<LanStatus>("lan_status"),
    forget: (phone?: string) => invoke<LanStatus>("lan_forget", { id: phone ?? null }),
    listen: (handler: (s: LanStatus) => void): Promise<UnlistenFn> => listen<LanStatus>("lan:status", (e) => handler(e.payload)),
  };
}

/** The plugin's native commands (`Plugin::command` in Rust) and the events it emits with `Host::emit`. */
export function pluginHost(id: string) {
  const file = (rel: string): string | null => {
    const f = pluginList().find((p) => p.id === id)?.data?.[game.current]?.[rel];
    if (!f) return null;
    const dot = rel.lastIndexOf(".");
    return convertFileSrc(`${id}/${f.hash}.${dot < 0 ? "bin" : rel.slice(dot + 1)}`, "pobplugin");
  };
  return {
    invoke: <T>(command: string, args?: unknown) => invoke<T>("plugin_call", { plugin: id, command, args: args ?? null }),
    listen: <T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> => listen<T>(`${id}:${event}`, (e) => handler(e.payload)),
    /** A URL for one of the open game's files in the plugin's `data`, or null when it lists no such file. */
    file,
    async json<T>(rel: string): Promise<T> {
      const url = file(rel);
      if (!url) throw new Error(`${id} has no file ${rel} for ${game.current}`);
      const res = await fetch(url);
      if (!res.ok) throw new Error(`${rel}: ${res.status}`);
      return (await res.json()) as T;
    },
  };
}
