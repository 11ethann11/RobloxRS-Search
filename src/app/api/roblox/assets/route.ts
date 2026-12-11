 
import { NextRequest, NextResponse } from "next/server";
import { call } from "@/lib/roblox-fetch";
import { enrichAssets, parseAssetIds } from "@/lib/assets";

export const dynamic = "force-dynamic";

/**
 * GET /api/roblox/assets?ids=1,2,3   → { assets: [...] }
 * GET /api/roblox/assets?id=123      → { asset: {...} }
 * Détails d'objets : description, créateur, prix, statut Limited, RAP…
 */
export async function GET(req: NextRequest) {
  const sp = req.nextUrl.searchParams;
  const ids = parseAssetIds(sp.get("ids") ?? sp.get("id"));

  if (!ids.length) {
    return NextResponse.json({ error: "Aucun identifiant d'objet valide." }, { status: 400 });
  }

  const assets = await enrichAssets(
    ids.map((assetId) => ({ assetId })),
    call,
    { withResale: true, limit: 6 },
  );

  if (ids.length === 1) return NextResponse.json({ asset: assets[0] ?? null });
  return NextResponse.json({ assets });
}
