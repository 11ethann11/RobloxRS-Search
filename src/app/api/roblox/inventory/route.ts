/* eslint-disable @typescript-eslint/no-explicit-any */
import { NextRequest, NextResponse } from "next/server";

export const dynamic = "force-dynamic";

const HEADERS = {
  "User-Agent": "Mozilla/5.0 (compatible; RobloxLookup/1.0)",
  Accept: "application/json",
};

// Types d'objets acceptés (liste blanche)
const ALLOWED = new Set([
  "Hat", "HairAccessory", "FaceAccessory", "NeckAccessory", "ShoulderAccessory",
  "FrontAccessory", "BackAccessory", "WaistAccessory", "Shirt", "TShirt", "Pants",
  "Face", "Gear", "Package", "Animation", "EmoteAnimation", "Decal", "Model",
  "Audio", "MeshPart", "Plugin", "Video",
]);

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
  url.searchParams.set("limit", "50");
  url.searchParams.set("sortOrder", "Desc");
  if (cursor) url.searchParams.set("cursor", cursor);

  try {
    const res = await fetch(url, { headers: HEADERS, cache: "no-store", signal: AbortSignal.timeout(10000) });
    if (res.status === 403) return NextResponse.json({ state: "private" });
    if (res.status === 429) {
      const retry = Number(res.headers.get("retry-after") ?? 10);
      return NextResponse.json({ state: "unavailable", code: 429, retryAfter: retry });
    }
    if (!res.ok) return NextResponse.json({ state: "unavailable", code: res.status });

    const json: any = await res.json();
    const list: any[] = json.data ?? [];

    // Miniatures des objets
    const thumbs: Record<number, string> = {};
    if (list.length && type !== "Audio") {
      try {
        const t = await fetch(
          `https://thumbnails.roblox.com/v1/assets?assetIds=${list.map((i) => i.assetId).join(",")}&size=150x150&format=Png`,
          { headers: HEADERS, cache: "no-store", signal: AbortSignal.timeout(8000) },
        );
        if (t.ok) {
          const tj: any = await t.json();
          for (const x of tj.data ?? []) if (x.imageUrl) thumbs[x.targetId] = x.imageUrl;
        }
      } catch {
        /* miniatures facultatives */
      }
    }

    return NextResponse.json({
      state: "ok",
      items: list.map((i) => ({
        assetId: i.assetId,
        name: i.name,
        created: i.created ?? null,
        image: thumbs[i.assetId] ?? null,
      })),
      nextCursor: json.nextPageCursor ?? null,
    });
  } catch {
    return NextResponse.json({ state: "unavailable" });
  }
}
