 
import { NextRequest, NextResponse } from "next/server";
import { call } from "@/lib/roblox-fetch";

export const dynamic = "force-dynamic";

/**
 * GET /api/roblox/thumbnail?badge=123   → miniature d'un badge de jeu
 * GET /api/roblox/thumbnail?asset=123   → miniature d'un objet
 * Redirige vers l'image Roblox (aucun stockage côté serveur).
 */
export async function GET(req: NextRequest) {
  const sp = req.nextUrl.searchParams;
  const badge = sp.get("badge");
  const asset = sp.get("asset");

  let url: string | null = null;
  if (badge && /^\d+$/.test(badge)) {
    const res = await call<any>(
      `https://thumbnails.roblox.com/v1/badges/icons?badgeIds=${badge}&size=150x150&format=Png`,
    );
    if (res.state === "ok") url = res.data.data?.[0]?.imageUrl ?? null;
  } else if (asset && /^\d+$/.test(asset)) {
    const res = await call<any>(
      `https://thumbnails.roblox.com/v1/assets?assetIds=${asset}&size=150x150&format=Png`,
    );
    if (res.state === "ok") url = res.data.data?.[0]?.imageUrl ?? null;
  }

  if (!url) return NextResponse.json({ error: "Miniature indisponible." }, { status: 404 });
  return NextResponse.redirect(url);
}
