 

import { call, unwrap } from "./roblox-fetch";
import { fetchAssetDetails, fetchResaleData } from "./assets";
import { mapLimit } from "./section";

export type Section<T = any> =
  | { state: "ok"; data: T }
  | { state: "private" }
  | { state: "forbidden" }
  | { state: "unavailable"; code?: number };

async function resolveUserId(query: string): Promise<number | null> {
  const q = query.trim().replace(/^@/, "");
  if (!q) return null;

  if (/^\d+$/.test(q)) {
    const byId = await call(`https://users.roblox.com/v1/users/${q}`);
    if (byId.state === "ok") return Number(q);
  }

  const res = await call<{ data: { id: number }[] }>(
    "https://users.roblox.com/v1/usernames/users",
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ usernames: [q], excludeBannedUsers: false }),
    },
  );
  if (res.state === "ok" && res.data.data?.length) return res.data.data[0].id;
  return null;
}

/* ------------------------------- Badges ------------------------------- */

/**
 * Badges système Roblox (Veteran, Bricksmith, Friendship…) :
 * - l'endpoint historique accountinformation/roblox-badges a été retiré (404 depuis nov. 2026) ;
 * - depuis janvier 2026 chaque badge possède une épingle (pin) de devant offerte aux détenteurs,
 *   et ces épingles sont visibles dans l'inventaire public.
 * On reconstruit donc les badges à partir de l'inventaire « FrontAccessory ».
 */
const BADGE_PIN_RULES: { set: RegExp; badge: string; icon: string }[] = [
  { set: /welcome\s*to\s*the\s*club|builders\s*club|^bc\b/i, badge: "Welcome To The Club", icon: "👋" },
  { set: /^veteran\s*badge$/i, badge: "Veteran", icon: "🎖️" },
  { set: /^friendship\s*badge/i, badge: "Friendship", icon: "🤝" },
  { set: /^ambassador\s*badge/i, badge: "Ambassador", icon: "🏅" },
  { set: /^inviter\s*badge/i, badge: "Inviter", icon: "✉️" },
  { set: /^homestead\s*badge/i, badge: "Homestead", icon: "🏡" },
  { set: /^bricksmith\s*badge/i, badge: "Bricksmith", icon: "🧱" },
  { set: /official\s*model\s*maker/i, badge: "Official Model Maker", icon: "🛠️" },
  { set: /^combat\s*initiation\s*badge/i, badge: "Combat Initiation", icon: "⚔️" },
  { set: /^warrior\s*badge/i, badge: "Warrior", icon: "🗡️" },
  { set: /^bloxxer\s*badge/i, badge: "Bloxxer", icon: "💥" },
  { set: /^administrator\s*badge/i, badge: "Administrator", icon: "🛡️" },
];

function badgePinMatch(name: string | null | undefined) {
  if (!name) return null;
  return BADGE_PIN_RULES.find((r) => r.set.test(name.trim())) ?? null;
}

type InventItem = { assetId: number; name: string; created?: string | null };

/** Récupère les épingles de badges présentes dans l'inventaire public. */
async function findBadgePins(userId: number) {
  const res = await call<any>(
    `https://inventory.roblox.com/v2/users/${userId}/inventory?assetTypes=FrontAccessory&limit=100&sortOrder=Desc`,
  );
  if (res.state !== "ok") return { state: res.state, pins: [] as any[] };

  const items: InventItem[] = res.data.data ?? [];
  const pins = items
    .map((i) => {
      const rule = badgePinMatch(i.name);
      return rule
        ? { badge: rule.badge, icon: rule.icon, assetId: i.assetId, itemName: i.name, granted: i.created ?? null }
        : null;
    })
    .filter(Boolean) as any[];

  return { state: "ok" as const, pins };
}

/** Badges de jeux (expériences). Roblox exige désormais une authentification (403). */
async function fetchGameBadges(userId: number) {
  const res = await call<any>(
    `https://badges.roblox.com/v1/users/${userId}/badges?limit=25&sortOrder=Desc`,
    { forbiddenMeansPrivate: false },
  );
  if (res.state !== "ok") return { state: res.state, list: [] as any[] };
  return {
    state: "ok" as const,
    list: (res.data.data ?? []).map((b: any) => ({
      id: b.id,
      name: b.name,
      description: b.description ?? null,
      image: `/api/roblox/thumbnail?badge=${b.id}`,
      awarded: b.statistics?.awardedCount ?? null,
      winRate: b.statistics?.winRatePercentage ?? null,
      created: b.created ?? null,
      game: b.awardingUniverse?.name ?? null,
      placeId: b.awardingUniverse?.rootPlaceId ?? null,
    })),
  };
}

/* ------------------------------- Profil ------------------------------- */

export async function getProfile(query: string) {
  const id = await resolveUserId(query);
  if (!id) return null;

  const base = `https://users.roblox.com/v1/users/${id}`;
  const [
    user,
    friendsCount,
    followersCount,
    followingsCount,
    headshot,
    bust,
    fullBody,
    canView,
    usernameHistory,
    groups,
    avatar,
    friends,
    createdGames,
    favoriteGames,
    badgePins,
    gameBadges,
  ] = await Promise.all([
    call(base),
    call(`https://friends.roblox.com/v1/users/${id}/friends/count`),
    call(`https://friends.roblox.com/v1/users/${id}/followers/count`),
    call(`https://friends.roblox.com/v1/users/${id}/followings/count`),
    call(`https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds=${id}&size=420x420&format=Png&isCircular=false`),
    call(`https://thumbnails.roblox.com/v1/users/avatar-bust?userIds=${id}&size=420x420&format=Png&isCircular=false`),
    call(`https://thumbnails.roblox.com/v1/users/avatar?userIds=${id}&size=420x420&format=Png&isCircular=false`),
    call(`https://inventory.roblox.com/v1/users/${id}/can-view-inventory`),
    call(`${base}/username-history?limit=25&sortOrder=Desc`),
    call(`https://groups.roblox.com/v2/users/${id}/groups/roles`),
    call(`https://avatar.roblox.com/v1/users/${id}/avatar`),
    call(`https://friends.roblox.com/v1/users/${id}/friends`),
    call(`https://games.roblox.com/v2/users/${id}/games?limit=25&sortOrder=Desc`),
    call(`https://games.roblox.com/v2/users/${id}/favorite/games?limit=25&sortOrder=Desc`),
    findBadgePins(id),
    fetchGameBadges(id),
  ]);

  const userData = unwrap<any>(user);
  if (!userData) return null;

  // Inventaire : on essaie directement de le lire. Seule une vraie réponse 403 = privé.
  // (can-view-inventory est souvent limité en débit / peu fiable, donc il ne sert que de secours)
  const collectibles = await call<any>(
    `https://inventory.roblox.com/v1/users/${id}/assets/collectibles?limit=100&sortOrder=Desc`,
  );
  const canViewValue: boolean | null =
    collectibles.state === "ok"
      ? true
      : collectibles.state === "private"
        ? unwrap<any>(canView)?.canView === true
          ? true
          : false
        : (unwrap<any>(canView)?.canView ?? null);

  // Miniatures des amis (12 premiers)
  const friendList: any[] = (unwrap<any>(friends)?.data ?? []).slice(0, 12);
  let friendThumbs: Record<number, string> = {};
  if (friendList.length) {
    const t = await call<any>(
      `https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds=${friendList
        .map((f) => f.id)
        .join(",")}&size=150x150&format=Png`,
    );
    if (t.state === "ok") {
      friendThumbs = Object.fromEntries((t.data.data ?? []).map((x: any) => [x.targetId, x.imageUrl]));
    }
  }

  const img = (s: Section<any>) => unwrap<any>(s)?.data?.[0]?.imageUrl ?? null;

  const collectiblesData = unwrap<any>(collectibles);
  const items: any[] = collectiblesData?.data ?? [];
  const limitedItems = await mapLimit(items.slice(0, 24), 6, async (i: any) => {
    const details = await fetchAssetDetails(i.assetId, call);
    let rap = i.recentAveragePrice ?? null;
    if (rap == null && (i.isLimited ?? details?.isLimited)) {
      const resale = await fetchResaleData(i.assetId, call);
      rap = resale?.rap ?? null;
    }
    return {
      assetId: i.assetId,
      name: details?.name ?? i.name,
      rap,
      serial: i.serialNumber ?? null,
      description: details?.description ?? null,
      creatorName: details?.creatorName ?? null,
      creatorType: details?.creatorType ?? null,
      price: details?.price ?? null,
      totalQuantity: details?.totalQuantity ?? null,
      isLimited: details?.isLimited ?? null,
      isLimitedUnique: details?.isLimitedUnique ?? null,
      assetTypeName: details?.assetTypeName ?? null,
    };
  });
  const totalRap = items.reduce((n, i) => n + (i.recentAveragePrice ?? 0), 0);

  // Avatar : on enrichit chaque accessoire (surtout ceux portés au dos/vêtements 3D)
  const avatarAssets: any[] = unwrap<any>(avatar)?.assets ?? [];
  const avatarDetailed = await mapLimit(avatarAssets, 6, async (a: any) => {
    const d = await fetchAssetDetails(a.id, call);
    return {
      id: a.id,
      name: d?.name ?? a.name,
      type: a.assetType?.name ?? null,
      description: d?.description ?? null,
      creatorName: d?.creatorName ?? null,
      creatorType: d?.creatorType ?? null,
      price: d?.price ?? null,
      assetTypeName: d?.assetTypeName ?? null,
      isLimited: d?.isLimited ?? null,
      isLimitedUnique: d?.isLimitedUnique ?? null,
    };
  });

  return {
    id,
    name: userData.name as string,
    displayName: userData.displayName as string,
    description: (userData.description as string) ?? "",
    created: userData.created as string,
    isBanned: !!userData.isBanned,
    hasVerifiedBadge: !!userData.hasVerifiedBadge,
    profileUrl: `https://www.roblox.com/users/${id}/profile`,
    images: { headshot: img(headshot), bust: img(bust), fullBody: img(fullBody) },
    counts: {
      friends: unwrap<any>(friendsCount)?.count ?? null,
      followers: unwrap<any>(followersCount)?.count ?? null,
      followings: unwrap<any>(followingsCount)?.count ?? null,
    },
    usernameHistory:
      usernameHistory.state === "ok"
        ? ({ state: "ok", data: usernameHistory.data.data.map((x: any) => x.name) } as Section<string[]>)
        : usernameHistory,
    inventory: {
      canView: canViewValue,
      collectibles:
        collectibles.state === "ok"
          ? {
              state: "ok" as const,
              data: {
                count: items.length,
                hasMore: !!collectiblesData?.nextPageCursor,
                totalRap,
                items: limitedItems,
              },
            }
          : collectibles,
    },
    groups:
      groups.state === "ok"
        ? ({
            state: "ok",
            data: (groups.data.data ?? []).map((g: any) => ({
              id: g.group.id,
              name: g.group.name,
              members: g.group.memberCount,
              role: g.role.name,
              rank: g.role.rank,
              verified: !!g.group.hasVerifiedBadge,
            })),
          } as Section<any[]>)
        : groups,
    gameBadges: {
      state: gameBadges.state,
      data: gameBadges.list,
    } as Section<any[]>,
    systemBadges:
      badgePins.state === "ok"
        ? ({ state: "ok", data: badgePins.pins } as Section<any[]>)
        : ({ state: badgePins.state } as Section<any[]>),
    avatar:
      avatar.state === "ok"
        ? ({
            state: "ok",
            data: {
              type: avatar.data.playerAvatarType,
              bodyColors: avatar.data.bodyColors ?? null,
              emotes: avatar.data.emotes ?? [],
              assets: avatarDetailed,
            },
          } as Section<any>)
        : avatar,
    friends:
      friends.state === "ok"
        ? ({
            state: "ok",
            data: friendList.map((f) => ({
              id: f.id,
              name: f.name,
              displayName: f.displayName,
              image: friendThumbs[f.id] ?? null,
            })),
          } as Section<any[]>)
        : friends,
    createdGames: mapGames(createdGames),
    favoriteGames: mapGames(favoriteGames),
  };
}

function mapGames(s: Section<any>): Section<any[]> {
  if (s.state !== "ok") return s;
  return {
    state: "ok",
    data: (s.data.data ?? []).map((g: any) => ({
      id: g.id,
      placeId: g.rootPlace?.id ?? null,
      name: g.name,
      visits: g.placeVisits ?? null,
      created: g.created ?? null,
    })),
  };
}

export type Profile = NonNullable<Awaited<ReturnType<typeof getProfile>>>;
