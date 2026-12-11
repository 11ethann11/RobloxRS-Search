 

/**
 * Représente l'état d'une information récupérée sur Roblox.
 * - ok          : la donnée est disponible
 * - private     : Roblox répond 403 (liste / inventaire privé)
 * - forbidden   : Roblox répond 403 mais ce n'est PAS une question de vie privée
 *                 (ex : badges de jeux qui exigent maintenant une authentification)
 * - unavailable : autre erreur (404, 429, réseau…)
 */
export type Section<T = any> =
  | { state: "ok"; data: T }
  | { state: "private" }
  | { state: "forbidden" }
  | { state: "unavailable"; code?: number };

export const HEADERS = {
  "User-Agent": "Mozilla/5.0 (compatible; RobloxLookup/1.0)",
  Accept: "application/json",
};

type CallOptions = {
  /** Quand Roblox renvoie 403, considérer que l'info est privée (comportement par défaut). */
  forbiddenMeansPrivate?: boolean;
};

export async function call<T = any>(url: string, init?: RequestInit & CallOptions): Promise<Section<T>> {
  const { forbiddenMeansPrivate = true, ...rest } = init ?? {};
  try {
    const res = await fetch(url, {
      ...rest,
      headers: { ...HEADERS, ...(rest.headers ?? {}) },
      cache: "no-store",
      signal: AbortSignal.timeout(10000),
    });
    if (res.status === 403) return forbiddenMeansPrivate ? { state: "private" } : { state: "forbidden" };
    if (!res.ok) return { state: "unavailable", code: res.status };
    return { state: "ok", data: (await res.json()) as T };
  } catch {
    return { state: "unavailable" };
  }
}

export const unwrap = <T>(s: Section<T>): T | null => (s.state === "ok" ? s.data : null);

/** Découpe un tableau en lots de `size` (pour les appels groupés Roblox). */
export function chunk<T>(list: T[], size: number): T[][] {
  const out: T[][] = [];
  for (let i = 0; i < list.length; i += size) out.push(list.slice(i, i + size));
  return out;
}

/** Exécute des promesses avec une concurrence limitée (évite les 429 de Roblox). */
export async function mapLimit<T, R>(
  list: T[],
  limit: number,
  fn: (item: T, index: number) => Promise<R>,
): Promise<R[]> {
  const results = new Array<R>(list.length);
  let cursor = 0;
  const workers = Array.from({ length: Math.min(limit, list.length) }, async () => {
    while (cursor < list.length) {
      const index = cursor++;
      results[index] = await fn(list[index], index);
    }
  });
  await Promise.all(workers);
  return results;
}
