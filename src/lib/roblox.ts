/* eslint-disable @typescript-eslint/no-explicit-any */

export type Section<T = any> =
  | { state: "ok"; data: T }
  | { state: "private" }
  | { state: "unavailable"; code?: number };

const HEADERS = {
  "User-Agent": "Mozilla/5.0 (compatible; RobloxLookup/1.0)",
  Accept: "application/json",
};

async function call<T = any>(url: string, init?: RequestInit): Promise<Section<T>> {
  try {
    const res = await fetch(url, {
      ...init,
      headers: { ...HEADERS, ...(init?.headers ?? {}) },
      cache: "no-store",
      signal: AbortSignal.timeout(10000),
    });
    if (res.status === 403) return { state: "private" };
    if (!res.ok) return { state: "unavailable", code: res.status };
    return { state: "ok", data: (await res.json()) as T };
  } catch {
    return { state: "unavailable" };
  }
}

const unwrap = <T>(s: Section<T>): T | null => (s.state === "ok" ? s.data : null);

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
    badges,
    robloxBadges,
    avatar,
    friends,
    createdGames,
    favoriteGames,
  ] = await Promise.all([
    call(base),
    call(`https://friends.roblox.com/v1/users/${id}/friends/count`),
    call(`https://friends.roblox.com/v1/users/${id}/followers/count`),
    call(`https://friends.roblox.com/v1/users/${id}/followings/count`),
    call(
      `https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds=${id}&size=420x420&format=Png&isCircular=false`,
    ),
    call(
      `https://thumbnails.roblox.com/v1/users/avatar-bust?userIds=${id}&size=420x420&format=Png&isCircular=false`,
    ),
    call(
      `https://thumbnails.roblox.com/v1/users/avatar?userIds=${id}&size=420x420&format=Png&isCircular=false`,
    ),
    call(`https://inventory.roblox.com/v1/users/${id}/can-view-inventory`),
    call(`${base}/username-history?limit=25&sortOrder=Desc`),
    call(`https://groups.roblox.com/v2/users/${id}/groups/roles`),
    call(`https://badges.roblox.com/v1/users/${id}/badges?limit=25&sortOrder=Desc`),
    call(`https://accountinformation.roblox.com/v1/users/${id}/roblox-badges`),
    call(`https://avatar.roblox.com/v1/users/${id}/avatar`),
    call(`https://friends.roblox.com/v1/users/${id}/friends`),
    call(`https://games.roblox.com/v2/users/${id}/games?limit=25&sortOrder=Desc`),
    call(`https://games.roblox.com/v2/users/${id}/favorite/games?limit=25&sortOrder=Desc`),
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
      friendThumbs = Object.fromEntries(
        (t.data.data ?? []).map((x: any) => [x.targetId, x.imageUrl]),
      );
    }
  }

  const img = (s: Section<any>) => unwrap<any>(s)?.data?.[0]?.imageUrl ?? null;

  const collectiblesData = unwrap<any>(collectibles);
  const items: any[] = collectiblesData?.data ?? [];
  const totalRap = items.reduce((n, i) => n + (i.recentAveragePrice ?? 0), 0);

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
                items: items.slice(0, 24).map((i) => ({
                  assetId: i.assetId,
                  name: i.name,
                  rap: i.recentAveragePrice ?? null,
                  serial: i.serialNumber ?? null,
                })),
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
    badges:
      badges.state === "ok"
        ? ({
            state: "ok",
            data: (badges.data.data ?? []).map((b: any) => ({
              id: b.id,
              name: b.name,
              awarded: b.statistics?.awardedCount ?? null,
              winRate: b.statistics?.winRatePercentage ?? null,
            })),
          } as Section<any[]>)
        : badges,
    robloxBadges:
      robloxBadges.state === "ok"
        ? ({
            state: "ok",
            data: (robloxBadges.data ?? []).map((b: any) => ({ name: b.name, description: b.description })),
          } as Section<any[]>)
        : robloxBadges,
    avatar:
      avatar.state === "ok"
        ? ({
            state: "ok",
            data: {
              type: avatar.data.playerAvatarType,
              bodyColors: avatar.data.bodyColors ?? null,
              assets: (avatar.data.assets ?? []).map((a: any) => ({
                id: a.id,
                name: a.name,
                type: a.assetType?.name ?? null,
              })),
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
