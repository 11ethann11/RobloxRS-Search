 

/**
 * Détail d'un objet (asset) Roblox : description, créateur, prix, statut Limited…
 * Toutes les routes utilisées ici sont publiques.
 */
import { mapLimit } from "./section";

const HEADERS = {
  "User-Agent": "Mozilla/5.0 (compatible; RobloxLookup/1.0)",
  Accept: "application/json",
};

export type AssetLike = {
  assetId: number;
  name?: string | null;
  assetType?: string | null;
  created?: string | null;
  image?: string | null;
};

export type AssetDetails = AssetLike & {
  description?: string | null;
  assetTypeId?: number | null;
  assetTypeName?: string | null;
  creatorName?: string | null;
  creatorId?: number | null;
  creatorType?: string | null;
  creatorVerified?: boolean;
  created?: string | null;
  updated?: string | null;
  price?: number | null;
  isForSale?: boolean;
  isLimited?: boolean;
  isLimitedUnique?: boolean;
  remaining?: number | null;
  totalQuantity?: number | null;
  sales?: number | null;
  lowestResalePrice?: number | null;
  rap?: number | null;
  collectibleItemId?: string | null;
};

/** Libellés français des types d'objets Roblox les plus courants. */
export const ASSET_TYPE_LABELS: Record<number, string> = {
  8: "Chapeau",
  11: "Chemise",
  12: "Pantalon",
  13: "Décalcomanie",
  17: "Tête",
  18: "Visage",
  19: "Gear",
  41: "Cheveux",
  42: "Accessoire de visage",
  43: "Accessoire de cou",
  44: "Accessoire d'épaule",
  45: "Épingle / accessoire de devant",
  46: "Accessoire de dos",
  47: "Accessoire de taille",
  48: "Animation (escalade)",
  49: "Animation (chute)",
  50: "Animation (saut)",
  51: "Animation (idle)",
  52: "Animation (course)",
  53: "Animation (nage)",
  54: "Animation (marche)",
  61: "Emote",
  62: "Modèle",
  64: "T-shirt",
  65: "Accessoire de chemise",
  66: "Accessoire de pantalon",
  67: "Veste",
  68: "Accessoire de short",
  69: "Accessoire de chaussettes",
  70: "Accessoire de chaussures gauches",
  71: "Accessoire de chaussures droites",
  72: "Accessoire de jupe",
  76: "Audio",
  78: "Animation d'humeur",
  79: "Tête dynamique",
  80: "Accessoire de sourcils",
  81: "Accessoire de cils",
  88: "Accessoire de t-shirt",
  89: "Accessoire de pull",
};

export function assetTypeLabel(id: number | null | undefined, fallback?: string | null) {
  if (id != null && ASSET_TYPE_LABELS[id]) return ASSET_TYPE_LABELS[id];
  return fallback ?? null;
}

type FetchJson = (url: string, init?: RequestInit & { forbiddenMeansPrivate?: boolean; timeoutMs?: number }) => Promise<
  { state: "ok"; data: any } | { state: "private" } | { state: "forbidden" } | { state: "unavailable"; code?: number }
>;

/** Détail complet d'un seul objet. Renvoie null si Roblox ne le connaît pas. */
export async function fetchAssetDetails(assetId: number, call: FetchJson): Promise<AssetDetails | null> {
  const res = await call(`https://economy.roblox.com/v2/assets/${assetId}/details`, {
    // un 403 sur economy signifie « objet masqué », pas « profil privé »
    forbiddenMeansPrivate: false,
  });
  if (res.state !== "ok" || !res.data) return null;
  const d = res.data;
  return {
    assetId,
    name: d.Name ?? null,
    description: d.Description ?? null,
    assetTypeId: d.AssetTypeId ?? null,
    assetTypeName: assetTypeLabel(d.AssetTypeId),
    creatorId: d.Creator?.CreatorTargetId ?? d.Creator?.Id ?? null,
    creatorName: d.Creator?.Name ?? null,
    creatorType: d.Creator?.CreatorType ?? null,
    creatorVerified: !!d.Creator?.HasVerifiedBadge,
    created: d.Created ?? null,
    updated: d.Updated ?? null,
    price: d.PriceInRobux ?? null,
    isForSale: !!d.IsForSale,
    isLimited: !!d.IsLimited,
    isLimitedUnique: !!d.IsLimitedUnique,
    remaining: d.Remaining ?? null,
    totalQuantity: d.CollectiblesItemDetails?.TotalQuantity ?? null,
    lowestResalePrice: d.CollectiblesItemDetails?.CollectibleLowestResalePrice ?? null,
    collectibleItemId: d.CollectibleItemId ?? null,
  };
}

/** Données de revente (RAP, ventes, prix le plus bas) — uniquement pour les objets limités. */
export async function fetchResaleData(assetId: number, call: FetchJson) {
  const res = await call(`https://economy.roblox.com/v1/assets/${assetId}/resale-data`, {
    forbiddenMeansPrivate: false,
  });
  if (res.state !== "ok" || !res.data) return null;
  return {
    rap: res.data.recentAveragePrice ?? null,
    sales: res.data.sales ?? null,
    remaining: res.data.numberRemaining ?? null,
  };
}

/**
 * Enrichit une liste d'objets (inventaire, avatar…) avec les détails.
 * `withResale` ajoute le RAP pour les objets limités (1 appel de plus par objet).
 */
export async function enrichAssets(
  assets: AssetLike[],
  call: FetchJson,
  opts: { withResale?: boolean; limit?: number } = {},
): Promise<(AssetDetails | AssetLike)[]> {
  const { withResale = false, limit = 6 } = opts;
  return mapLimit(assets, limit, async (asset) => {
    const details = await fetchAssetDetails(asset.assetId, call);
    if (!details) return asset;
    const merged: AssetDetails = { ...details, image: asset.image ?? null, assetType: asset.assetType ?? details.assetTypeName };
    if (withResale && (details.isLimited || details.isLimitedUnique)) {
      const resale = await fetchResaleData(asset.assetId, call);
      if (resale) {
        merged.rap = resale.rap;
        merged.sales = resale.sales;
      }
    }
    return merged;
  });
}

/** Petite liste d'identifiants d'objets valides (dédupliqués). */
export function parseAssetIds(raw: string | null, max = 24): number[] {
  if (!raw) return [];
  const ids = raw
    .split(",")
    .map((x) => Number(x.trim()))
    .filter((n) => Number.isInteger(n) && n > 0);
  return [...new Set(ids)].slice(0, max);
}
