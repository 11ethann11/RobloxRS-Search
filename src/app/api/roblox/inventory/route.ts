 
import { NextRequest, NextResponse } from "next/server";
import { call } from "@/lib/roblox-fetch";
import { fetchAssetDetails, fetchResaleData } from "@/lib/assets";
import { mapLimit } from "@/lib/section";

export const dynamic = "force-dynamic";

// Types d'objets acceptés (liste blanche)
const ALLOWED = new Set([
  "Hat", "HairAccessory", "FaceAccessory", "NeckAccessory", "ShoulderAccessory",
  "FrontAccessory", "BackAccessory", "WaistAccessory", "Shirt", "TShirt", "Pants",
  "Face", "Gear", "Package", "Animation", "EmoteAnimation", "Decal", "Model",
  "Audio", "MeshPart", "Plugin", "Video",
  // ajouts : vêtements 3D, têtes dynamiques, émotes
  "TShirtAccessory", "ShirtAccessory", "PantsAccessory", "JacketAccessory",
  "SweaterAccessory", "ShortsAccessory", "DressSkirtAccessory",
  "LeftShoeAccessory", "RightShoeAccessory", "SocksAccessory",
  "EyebrowAccessory", "EyelashAccessory", "MoodAnimation", "DynamicHead",
  "ClimbAnimation", "FallAnimation", "IdleAnimation", "JumpAnimation",
  "RunAnimation", "SwimAnimation", "WalkAnimation",
]);

/** Types qui ne renvoient pas de données de revente / prix utiles. */
const NO_RESALE = new Set(["Audio", "Video", "Plugin", "Model", "Decal", "MeshPart"]);

const LIMIT = 50;

export async function GET(req: NextRequest) {
  const sp = req.nextUrl.searchParams;
  const id = sp.get("id") ?? "";
  const type = sp.get("type") ?? "";
  const cursor = sp.get("cursor") ?? "";

  if (!/^\d+$/.test(id) || !ALLOWED.has(type)) {
    return NextResponse.json({ state: "unavailable", error: "Paramètres invalides." }, { status: 400 });
  }

  const url = new URL(`https://inventory.roblox.com/v2/users/${id}/inventory`);
  url.searchParams.set("assetTypes", type);
  url.searchParams.set("limit", String(LIMIT));
  url.searchParams.set("sortOrder", "Desc");
  if (cursor) url.searchParams.set("cursor", cursor);

  const res = await call<any>(url.toString());
  if (res.state === "private") return NextResponse.json({ state: "private" });
  if (res.state !== "ok") {
    return NextResponse.json({ state: "unavailable", code: res.state === "unavailable" ? res.code : undefined });
  }

  const json = res.data;
  const list: any[] = json.data ?? [];

  // Miniatures des objets
  const thumbs: Record<number, string> = {};
  if (list.length && type !== "Audio") {
    const t = await call<any>(
      `https://thumbnails.roblox.com/v1/assets?assetIds=${list.map((i) => i.assetId).join(",")}&size=150x150&format=Png`,
      { timeoutMs: 8000 },
    );
    if (t.state === "ok") {
      for (const x of t.data.data ?? []) if (x.imageUrl) thumbs[x.targetId] = x.imageUrl;
    }
  }

  // Détails (créateur, prix, Limited…) et RAP des objets limités de la page.
  const details = await mapLimit(list, 6, async (i: any) => {
    const d = await fetchAssetDetails(i.assetId, call);
    if (!d) return null;
    if (!NO_RESALE.has(type) && (d.isLimited || d.isLimitedUnique)) {
      const r = await fetchResaleData(i.assetId, call);
      if (r) {
        d.rap = r.rap;
        d.sales = r.sales;
      }
    }
    return d;
  });

  return NextResponse.json({
    state: "ok",
    items: list.map((i: any, k: number) => ({
      ...(details[k] ?? {}),
      assetId: i.assetId,
      name: details[k]?.name ?? i.name,
      assetType: i.assetType,
      // `created` = date de parution de l'objet, `acquired` = date d'ajout à l'inventaire
      created: details[k]?.created ?? null,
      acquired: i.created ?? null,
      image: thumbs[i.assetId] ?? null,
    })),
    nextCursor: json.nextPageCursor ?? null,
    prevCursor: json.previousPageCursor ?? null,
  });
}
