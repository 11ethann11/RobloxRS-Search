 

/**
 * Mode « fixtures » : quand ROBLOX_FIXTURES=1, les appels Roblox sont servis
 * depuis fixtures/roblox.json au lieu du réseau. Utile pour les tests et pour
 * faire tourner l'app dans un environnement sans accès à Roblox.
 *
 * Format du fichier :
 * {
 *   "exact": { "<url complète>": { "status": 200, "body": … } },
 *   "rules": [ { "match": "inventory.roblox.com/v2/users/\\d+/inventory", "status": 200, "body": … } ]
 * }
 */
import fs from "node:fs";
import path from "node:path";

export type Fixture = { status: number; body: unknown };

let cache: { exact: Record<string, Fixture>; rules: (Fixture & { match: string })[] } | null = null;
let loaded = false;

function load() {
  if (loaded) return cache;
  loaded = true;
  if (process.env.ROBLOX_FIXTURES !== "1") return (cache = null);
  if (process.env.ROBLOX_FIXTURES_DEBUG === "1") process.env.ROBLOX_FIXTURES_CACHEBUST = String(Date.now());
  const file = process.env.ROBLOX_FIXTURES_FILE
    ? path.resolve(process.env.ROBLOX_FIXTURES_FILE)
    : path.join(process.cwd(), "fixtures", "roblox.json");
  try {
    const json = JSON.parse(fs.readFileSync(file, "utf8"));
    cache = { exact: json.exact ?? {}, rules: json.rules ?? [] };
    if (process.env.ROBLOX_FIXTURES_DEBUG === "1") {
      console.log(`[fixtures] ${Object.keys(cache.exact).length} urls, ${cache.rules.length} règles`);
    }
  } catch (e) {
    if (process.env.ROBLOX_FIXTURES_DEBUG === "1") console.error("[fixtures] lecture impossible", e);
    cache = null;
  }
  return cache;
}

export function applyFixture(url: string): Fixture | null {
  const fx = load();
  if (!fx) return null;
  if (fx.exact[url]) return fx.exact[url];
  for (const rule of fx.rules) {
    if (new RegExp(rule.match).test(url)) return { status: rule.status, body: rule.body };
  }
  // Endpoint Roblox non enregistré : on simule un 404 pour rester hors-ligne.
  return { status: 404, body: { errors: [{ code: 404, message: "Not found (fixture)" }] } };
}
