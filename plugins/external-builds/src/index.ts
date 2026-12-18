import { definePlugin, m } from "$lib/plugin-api";

export default definePlugin({
  id: "external-builds",
  name: () => m.external_builds_name(),
  description: () => m.external_builds_description(),
  author: "Tunahan Yeniyayla",
  games: ["poe1", "poe2"],
  communitySources: [
    { id: "ninja", game: "poe2", label: () => "poe.ninja", component: () => import("./Catalogue.svelte") },
    { id: "maxroll", game: "poe2", label: () => "Maxroll", component: () => import("./Catalogue.svelte") },
    { id: "mobalytics", game: "poe2", label: () => "Mobalytics", component: () => import("./Catalogue.svelte") },
    { id: "pohx", game: "poe1", label: () => m.external_builds_pohx(), component: () => import("./Catalogue.svelte") },
    { id: "quantrik", game: "poe1", label: () => m.external_builds_quantrik(), component: () => import("./Catalogue.svelte") },
    { id: "poe2brain", game: "poe2", label: () => "PoE2Brain", component: () => import("./Catalogue.svelte") },
  ],
});
