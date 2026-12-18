export type BuildSource = { title: string; author: string; url: string; buildUrl: string; catalogue: string };
export type SourcePayload = { format: "pob" | "planner"; value: string; game: string };
export type SourcePreview = {
  kind: string; game: string; text: string; character?: Record<string, string | number>;
  skills?: string[]; trees?: { version: string; keystones: string[] }[];
  variants?: { id: string; name: string }[]; passive_count?: number; skill_count?: number;
  payload?: SourcePayload;
};

export function sourceAttribution(source: BuildSource): string {
  return [...new Set([source.title, source.author, source.catalogue, source.buildUrl])].join("\n");
}

export async function importSource(
  source: BuildSource,
  pastedCode: string | undefined,
  io: {
    exportCode: (url: string) => Promise<string | SourcePayload>;
    inspect: (code: string) => Promise<{ game: string }>;
    game: () => string;
    load: (code: string, title: string) => Promise<unknown>;
    loadPlanner?: (json: string, title: string) => Promise<unknown>;
  },
): Promise<BuildSource | null> {
  const exported = pastedCode?.trim() || await io.exportCode(source.buildUrl);
  const payload = typeof exported === "string" ? { format: "pob", value: exported, game: "" } : exported;
  const preview = payload.format === "planner" ? payload : await io.inspect(payload.value);
  if (preview.game !== io.game()) throw new Error("source_wrong_game");
  const result = payload.format === "planner" ? await io.loadPlanner?.(payload.value, source.title) : await io.load(payload.value, source.title);
  return result ? { ...source } : null;
}
