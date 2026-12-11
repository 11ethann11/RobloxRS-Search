 

/**
 * Petites aides partagées par les routes /api/roblox/*.
 * Le mode « fixtures » permet de faire tourner l'app sans réseau Roblox
 * (tests hors-ligne) : voir src/lib/fixtures.ts.
 */
import { applyFixture } from "./fixtures";
import type { Section } from "./section";

export type { Section } from "./section";
export { unwrap, chunk, mapLimit } from "./section";

const HEADERS = {
  "User-Agent": "Mozilla/5.0 (compatible; RobloxLookup/1.0)",
  Accept: "application/json",
};

type CallOptions = {
  /** 403 = info privée (par défaut). Mettre false quand le 403 signifie « auth requise ». */
  forbiddenMeansPrivate?: boolean;
  timeoutMs?: number;
};

export async function call<T = any>(url: string, init?: RequestInit & CallOptions): Promise<Section<T>> {
  const { forbiddenMeansPrivate = true, timeoutMs = 10000, ...rest } = init ?? {};

  const fixture = applyFixture(url);
  if (fixture) {
    if (fixture.status === 403) return forbiddenMeansPrivate ? { state: "private" } : { state: "forbidden" };
    if (fixture.status >= 400) return { state: "unavailable", code: fixture.status };
    return { state: "ok", data: fixture.body as T };
  }

  try {
    const res = await fetch(url, {
      ...rest,
      headers: { ...HEADERS, ...((rest.headers as Record<string, string>) ?? {}) },
      cache: "no-store",
      signal: AbortSignal.timeout(timeoutMs),
    });
    if (res.status === 403) return forbiddenMeansPrivate ? { state: "private" } : { state: "forbidden" };
    if (!res.ok) return { state: "unavailable", code: res.status };
    return { state: "ok", data: (await res.json()) as T };
  } catch {
    return { state: "unavailable" };
  }
}
