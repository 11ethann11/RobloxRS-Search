import { NextRequest, NextResponse } from "next/server";
import { getProfile } from "@/lib/roblox";

export const dynamic = "force-dynamic";

export async function GET(req: NextRequest) {
  const q = req.nextUrl.searchParams.get("q")?.trim() ?? "";
  if (!q || q.length > 50) {
    return NextResponse.json({ error: "Entre un nom d'utilisateur ou un ID valide." }, { status: 400 });
  }
  const profile = await getProfile(q);
  if (!profile) {
    return NextResponse.json({ error: "Joueur introuvable." }, { status: 404 });
  }
  return NextResponse.json(profile);
}
