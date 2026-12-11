"use client";
/* eslint-disable @typescript-eslint/no-explicit-any */

import { useCallback, useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import {
  Award,
  Backpack,
  Ban,
  BadgeCheck,
  ExternalLink,
  Gamepad2,
  History,
  Loader2,
  Lock,
  LockOpen,
  Medal,
  Search,
  Shirt,
  Star,
  TriangleAlert,
  Users,
  UsersRound,
  Gem,
  RefreshCw,
} from "lucide-react";
import type { Profile, Section } from "@/lib/roblox";

const nf = new Intl.NumberFormat("fr-FR");
const fmt = (n: number | null | undefined) => (n == null ? "—" : nf.format(n));
const fmtDate = (d?: string | null) =>
  d ? new Date(d).toLocaleDateString("fr-FR", { year: "numeric", month: "long", day: "numeric" }) : "—";

function accountAge(created: string) {
  const days = Math.floor((Date.now() - new Date(created).getTime()) / 86400000);
  const y = Math.floor(days / 365);
  const m = Math.floor((days % 365) / 30);
  return `${nf.format(days)} jours (${y} an${y > 1 ? "s" : ""}, ${m} mois)`;
}

function Card({
  title,
  icon: Icon,
  children,
  badge,
  className = "",
}: {
  title: string;
  icon: React.ComponentType<{ className?: string }>;
  children: ReactNode;
  badge?: ReactNode;
  className?: string;
}) {
  return (
    <section className={`rounded-2xl border border-slate-800 bg-slate-900/70 p-5 ${className}`}>
      <div className="mb-3 flex items-center justify-between gap-2">
        <h2 className="flex items-center gap-2 text-lg font-semibold">
          <Icon className="h-5 w-5 text-sky-400" />
          {title}
        </h2>
        {badge}
      </div>
      {children}
    </section>
  );
}

function Locked({ text = "Cette information est privée." }: { text?: string }) {
  return (
    <p className="flex items-center gap-2 rounded-lg bg-amber-500/10 px-3 py-2 text-sm text-amber-300">
      <Lock className="h-4 w-4 shrink-0" /> {text}
    </p>
  );
}

function Unavailable({ code }: { code?: number }) {
  return (
    <p className="flex items-center gap-2 rounded-lg bg-slate-800 px-3 py-2 text-sm text-slate-400">
      <TriangleAlert className="h-4 w-4 shrink-0" />
      {code === 429
        ? "Roblox limite les requêtes, réessaie dans quelques secondes."
        : `Information indisponible${code ? ` (erreur ${code})` : ""}.`}
    </p>
  );
}

function Empty({ text }: { text: string }) {
  return <p className="text-sm text-slate-400">{text}</p>;
}

/** Affiche une section selon son état (ok / privé / indisponible) */
function Guard<T>({
  s,
  empty,
  privateText,
  children,
}: {
  s: Section<T>;
  empty?: string;
  privateText?: string;
  children: (d: T) => ReactNode;
}) {
  if (s.state === "private") return <Locked text={privateText} />;
  if (s.state === "unavailable") return <Unavailable code={s.code} />;
  if (Array.isArray(s.data) && s.data.length === 0) return <Empty text={empty ?? "Aucune donnée."} />;
  return <>{children(s.data)}</>;
}

function Stat({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="rounded-xl bg-slate-800/70 px-4 py-3">
      <div className="text-xs uppercase tracking-wide text-slate-400">{label}</div>
      <div className="mt-1 flex items-center gap-2 text-xl font-bold">{value}</div>
    </div>
  );
}

function GameList({ s, empty }: { s: Section<any[]>; empty: string }) {
  return (
    <Guard s={s} empty={empty} privateText="Cette liste est privée.">
      {(games) => (
        <ul className="space-y-2">
          {games.map((g) => (
            <li key={g.id} className="flex items-center justify-between gap-3 rounded-lg bg-slate-800/60 px-3 py-2 text-sm">
              <a
                href={g.placeId ? `https://www.roblox.com/games/${g.placeId}` : undefined}
                target="_blank"
                rel="noreferrer"
                className="truncate font-medium text-sky-300 hover:underline"
              >
                {g.name}
              </a>
              {g.visits != null && <span className="shrink-0 text-slate-400">{fmt(g.visits)} visites</span>}
            </li>
          ))}
        </ul>
      )}
    </Guard>
  );
}

/* ------------------------------ Inventaire complet ------------------------------ */

const TABS: { type: string; label: string }[] = [
  { type: "Hat", label: "Chapeaux" },
  { type: "HairAccessory", label: "Cheveux" },
  { type: "FaceAccessory", label: "Visage (acc.)" },
  { type: "NeckAccessory", label: "Cou" },
  { type: "ShoulderAccessory", label: "Épaules" },
  { type: "FrontAccessory", label: "Devant" },
  { type: "BackAccessory", label: "Dos" },
  { type: "WaistAccessory", label: "Taille" },
  { type: "Shirt", label: "Chemises" },
  { type: "TShirt", label: "T-shirts" },
  { type: "Pants", label: "Pantalons" },
  { type: "Face", label: "Visages" },
  { type: "Gear", label: "Gears" },
  { type: "Package", label: "Packs" },
  { type: "Animation", label: "Animations" },
  { type: "EmoteAnimation", label: "Emotes" },
  { type: "Decal", label: "Decals" },
  { type: "Model", label: "Modèles" },
  { type: "Audio", label: "Audio" },
  { type: "MeshPart", label: "Meshes" },
  { type: "Plugin", label: "Plugins" },
  { type: "Video", label: "Vidéos" },
];

type TabState = {
  items: any[];
  cursor: string | null;
  loaded: boolean;
  loading: boolean;
  status: "ok" | "private" | "unavailable";
  code?: number;
};

function FullInventory({ userId }: { userId: number }) {
  const [active, setActive] = useState(TABS[0].type);
  const [tabs, setTabs] = useState<Record<string, TabState>>({});
  const started = useRef(false);
  const tabsRef = useRef<Record<string, TabState>>({});
  useEffect(() => {
    tabsRef.current = tabs;
  }, [tabs]);

  const load = useCallback(
    async (type: string, more = false) => {
      const cursor: string | null = more ? (tabsRef.current[type]?.cursor ?? null) : null;
      setTabs((prev) => {
        const cur = prev[type];
        return {
          ...prev,
          [type]: { items: more ? (cur?.items ?? []) : [], cursor: cur?.cursor ?? null, loaded: false, loading: true, status: "ok" },
        };
      });
      try {
        const qs = new URLSearchParams({ id: String(userId), type });
        if (more && cursor) qs.set("cursor", cursor);
        const res = await fetch(`/api/roblox/inventory?${qs}`);
        const json = await res.json();
        setTabs((prev) => {
          const cur = prev[type];
          if (json.state === "ok") {
            return {
              ...prev,
              [type]: {
                items: [...(more ? (cur?.items ?? []) : []), ...json.items],
                cursor: json.nextCursor,
                loaded: true,
                loading: false,
                status: "ok",
              },
            };
          }
          return {
            ...prev,
            [type]: { items: cur?.items ?? [], cursor: cur?.cursor ?? null, loaded: true, loading: false, status: json.state, code: json.code },
          };
        });
      } catch {
        setTabs((prev) => ({
          ...prev,
          [type]: { items: prev[type]?.items ?? [], cursor: prev[type]?.cursor ?? null, loaded: true, loading: false, status: "unavailable" },
        }));
      }
    },
    [userId],
  );

  // Charge automatiquement le premier onglet
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    load(TABS[0].type);
  }, [load]);

  function select(type: string) {
    setActive(type);
    if (!tabs[type]) load(type);
  }

  const t = tabs[active];

  return (
    <div>
      <div className="mb-4 flex flex-wrap gap-1.5">
        {TABS.map((x) => {
          const st = tabs[x.type];
          const count = st?.loaded && st.status === "ok" ? st.items.length : null;
          return (
            <button
              key={x.type}
              onClick={() => select(x.type)}
              className={`rounded-full px-3 py-1 text-sm transition ${
                active === x.type ? "bg-sky-600 text-white" : "bg-slate-800 text-slate-300 hover:bg-slate-700"
              }`}
            >
              {x.label}
              {count != null && (
                <span className="ml-1.5 text-xs opacity-70">
                  {count}
                  {st?.cursor ? "+" : ""}
                </span>
              )}
            </button>
          );
        })}
      </div>

      {!t || (t.loading && t.items.length === 0) ? (
        <p className="flex items-center gap-2 text-sm text-slate-400">
          <Loader2 className="h-4 w-4 animate-spin" /> Chargement…
        </p>
      ) : t.status === "private" ? (
        <Locked text="L'inventaire de ce joueur est en privé." />
      ) : t.status === "unavailable" && t.items.length === 0 ? (
        <div className="space-y-2">
          <Unavailable code={t.code} />
          <button
            onClick={() => load(active)}
            className="flex items-center gap-2 rounded-lg bg-slate-800 px-3 py-1.5 text-sm hover:bg-slate-700"
          >
            <RefreshCw className="h-4 w-4" /> Réessayer
          </button>
        </div>
      ) : t.items.length === 0 ? (
        <Empty text="Aucun objet dans cette catégorie." />
      ) : (
        <>
          <ul className="grid max-h-[28rem] grid-cols-2 gap-3 overflow-auto pr-1 sm:grid-cols-3 md:grid-cols-4">
            {t.items.map((i, k) => (
              <li key={`${i.assetId}-${k}`} className="rounded-xl bg-slate-800/60 p-2">
                <a href={`https://www.roblox.com/catalog/${i.assetId}`} target="_blank" rel="noreferrer">
                  {i.image ? (
                    // eslint-disable-next-line @next/next/no-img-element
                    <img src={i.image} alt={i.name} loading="lazy" className="aspect-square w-full rounded-lg bg-slate-900 object-cover" />
                  ) : (
                    <div className="flex aspect-square w-full items-center justify-center rounded-lg bg-slate-900">
                      <Shirt className="h-8 w-8 text-slate-600" />
                    </div>
                  )}
                  <div className="mt-1.5 truncate text-xs font-medium hover:underline" title={i.name}>
                    {i.name}
                  </div>
                </a>
              </li>
            ))}
          </ul>
          <div className="mt-3 flex items-center justify-between gap-3 text-sm text-slate-400">
            <span>
              {t.items.length} objet{t.items.length > 1 ? "s" : ""} chargé{t.items.length > 1 ? "s" : ""}
              {t.cursor ? " (il y en a d'autres)" : ""}
            </span>
            {t.status === "unavailable" && <span className="text-amber-300">Limite Roblox atteinte, réessaie.</span>}
            {t.cursor && (
              <button
                disabled={t.loading}
                onClick={() => load(active, true)}
                className="flex items-center gap-2 rounded-lg bg-sky-600 px-3 py-1.5 font-medium text-white hover:bg-sky-500 disabled:opacity-50"
              >
                {t.loading && <Loader2 className="h-4 w-4 animate-spin" />} Charger plus
              </button>
            )}
          </div>
        </>
      )}
    </div>
  );
}

/* ------------------------------ Profil ------------------------------ */

function ProfileView({ p }: { p: Profile }) {
  const inv = p.inventory;
  return (
    <div className="space-y-5">
      <div className="flex flex-col gap-5 rounded-2xl border border-slate-800 bg-gradient-to-br from-slate-900 to-slate-900/40 p-5 sm:flex-row">
        {p.images.bust || p.images.headshot ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={(p.images.bust ?? p.images.headshot) as string}
            alt={p.name}
            className="h-40 w-40 shrink-0 rounded-2xl bg-slate-800 object-cover"
          />
        ) : (
          <div className="h-40 w-40 shrink-0 rounded-2xl bg-slate-800" />
        )}
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="text-2xl font-bold">{p.displayName}</h1>
            {p.hasVerifiedBadge && <BadgeCheck className="h-6 w-6 text-sky-400" aria-label="Badge vérifié" />}
            {p.isBanned && (
              <span className="flex items-center gap-1 rounded-full bg-red-500/20 px-2 py-0.5 text-xs font-semibold text-red-300">
                <Ban className="h-3.5 w-3.5" /> Banni
              </span>
            )}
          </div>
          <p className="text-slate-400">@{p.name}</p>
          <dl className="mt-3 grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
            <div><dt className="inline text-slate-400">ID : </dt><dd className="inline font-mono">{p.id}</dd></div>
            <div><dt className="inline text-slate-400">Création : </dt><dd className="inline">{fmtDate(p.created)}</dd></div>
            <div className="sm:col-span-2"><dt className="inline text-slate-400">Ancienneté : </dt><dd className="inline">{accountAge(p.created)}</dd></div>
          </dl>
          <p className="mt-3 whitespace-pre-wrap break-words rounded-lg bg-slate-800/60 p-3 text-sm text-slate-300">
            {p.description?.trim() || "Aucune description."}
          </p>
          <a
            href={p.profileUrl}
            target="_blank"
            rel="noreferrer"
            className="mt-3 inline-flex items-center gap-2 rounded-lg bg-sky-600 px-3 py-1.5 text-sm font-medium hover:bg-sky-500"
          >
            Voir sur Roblox <ExternalLink className="h-4 w-4" />
          </a>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <Stat label="Amis" value={fmt(p.counts.friends)} />
        <Stat label="Followers" value={fmt(p.counts.followers)} />
        <Stat label="Suivis" value={fmt(p.counts.followings)} />
        <Stat
          label="Inventaire"
          value={
            inv.canView === null ? (
              "?"
            ) : inv.canView ? (
              <>
                <LockOpen className="h-5 w-5 text-emerald-400" /> Public
              </>
            ) : (
              <>
                <Lock className="h-5 w-5 text-amber-400" /> Privé
              </>
            )
          }
        />
      </div>

      <Card title="Inventaire complet" icon={Backpack}>
        {inv.canView === false ? (
          <Locked text="L'inventaire de ce joueur est en privé." />
        ) : (
          <FullInventory userId={p.id} />
        )}
      </Card>

      <div className="grid gap-5 lg:grid-cols-2">
        <Card title="Objets Limited" icon={Gem}>
          {inv.canView === false ? (
            <Locked text="L'inventaire de ce joueur est en privé." />
          ) : (
            <Guard s={inv.collectibles} empty="Aucun objet Limited." privateText="L'inventaire de ce joueur est en privé.">
              {(c: any) =>
                c.count === 0 ? (
                  <Empty text="Aucun objet Limited." />
                ) : (
                  <>
                    <div className="mb-3 grid grid-cols-2 gap-3">
                      <Stat label={`Objets${c.hasMore ? " (100+)" : ""}`} value={fmt(c.count)} />
                      <Stat label="RAP total" value={`${fmt(c.totalRap)} R$`} />
                    </div>
                    <ul className="max-h-72 space-y-1 overflow-auto pr-1">
                      {c.items.map((i: any, k: number) => (
                        <li key={k} className="flex justify-between gap-3 rounded-lg bg-slate-800/60 px-3 py-1.5 text-sm">
                          <a
                            href={`https://www.roblox.com/catalog/${i.assetId}`}
                            target="_blank"
                            rel="noreferrer"
                            className="truncate text-sky-300 hover:underline"
                          >
                            {i.name}
                          </a>
                          <span className="shrink-0 text-slate-400">
                            {i.serial ? `#${i.serial} · ` : ""}
                            {i.rap != null ? `${fmt(i.rap)} R$` : "—"}
                          </span>
                        </li>
                      ))}
                    </ul>
                  </>
                )
              }
            </Guard>
          )}
        </Card>

        <Card title="Avatar actuel" icon={Shirt}>
          <div className="flex gap-4">
            {p.images.fullBody && (
              // eslint-disable-next-line @next/next/no-img-element
              <img src={p.images.fullBody} alt="Avatar" className="h-40 w-40 shrink-0 rounded-xl bg-slate-800" />
            )}
            <Guard s={p.avatar} empty="Aucun accessoire.">
              {(a: any) => (
                <div className="min-w-0 flex-1 text-sm">
                  <p className="mb-2 text-slate-400">Type : {a.type ?? "—"}</p>
                  <ul className="max-h-36 space-y-1 overflow-auto">
                    {a.assets.map((x: any) => (
                      <li key={x.id} className="truncate">
                        <span className="text-slate-500">{x.type} · </span>
                        <a href={`https://www.roblox.com/catalog/${x.id}`} target="_blank" rel="noreferrer" className="hover:underline">
                          {x.name}
                        </a>
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </Guard>
          </div>
        </Card>

        <Card title="Amis" icon={Users} badge={<span className="text-sm text-slate-400">{fmt(p.counts.friends)} au total</span>}>
          <Guard s={p.friends} empty="Aucun ami." privateText="La liste d'amis est privée.">
            {(list) => (
              <ul className="grid grid-cols-3 gap-3 sm:grid-cols-4">
                {list.map((f: any) => (
                  <li key={f.id} className="text-center">
                    <a href={`https://www.roblox.com/users/${f.id}/profile`} target="_blank" rel="noreferrer">
                      {f.image ? (
                        // eslint-disable-next-line @next/next/no-img-element
                        <img src={f.image} alt={f.name} className="mx-auto h-16 w-16 rounded-full bg-slate-800" />
                      ) : (
                        <div className="mx-auto h-16 w-16 rounded-full bg-slate-800" />
                      )}
                      <div className="mt-1 truncate text-xs hover:underline">{f.displayName}</div>
                    </a>
                  </li>
                ))}
              </ul>
            )}
          </Guard>
        </Card>

        <Card title="Groupes" icon={UsersRound}>
          <Guard s={p.groups} empty="Aucun groupe." privateText="Les groupes sont privés.">
            {(list) => (
              <ul className="max-h-72 space-y-1 overflow-auto pr-1">
                {list.map((g: any) => (
                  <li key={g.id} className="flex justify-between gap-3 rounded-lg bg-slate-800/60 px-3 py-1.5 text-sm">
                    <a href={`https://www.roblox.com/groups/${g.id}`} target="_blank" rel="noreferrer" className="truncate text-sky-300 hover:underline">
                      {g.name}
                    </a>
                    <span className="shrink-0 text-slate-400">{g.role} · {fmt(g.members)} membres</span>
                  </li>
                ))}
              </ul>
            )}
          </Guard>
        </Card>

        <Card title="Jeux créés" icon={Gamepad2}>
          <GameList s={p.createdGames} empty="Aucun jeu public créé." />
        </Card>

        <Card title="Jeux favoris" icon={Star}>
          <GameList s={p.favoriteGames} empty="Aucun jeu favori (ou liste privée)." />
        </Card>

        <Card title="Badges Roblox officiels" icon={Medal}>
          <Guard s={p.robloxBadges} empty="Aucun badge officiel.">
            {(list) => (
              <div className="flex flex-wrap gap-2">
                {list.map((b: any) => (
                  <span key={b.name} title={b.description} className="rounded-full bg-indigo-500/20 px-3 py-1 text-sm text-indigo-200">
                    {b.name}
                  </span>
                ))}
              </div>
            )}
          </Guard>
        </Card>

        <Card title="Derniers badges de jeux" icon={Award}>
          <Guard s={p.badges} empty="Aucun badge (ou liste privée)." privateText="Les badges sont privés.">
            {(list) => (
              <ul className="max-h-64 space-y-1 overflow-auto pr-1">
                {list.map((b: any) => (
                  <li key={b.id} className="flex justify-between gap-3 rounded-lg bg-slate-800/60 px-3 py-1.5 text-sm">
                    <span className="truncate">{b.name}</span>
                    {b.awarded != null && <span className="shrink-0 text-slate-400">{fmt(b.awarded)} obtenus</span>}
                  </li>
                ))}
              </ul>
            )}
          </Guard>
        </Card>

        <Card title="Anciens pseudos" icon={History}>
          <Guard s={p.usernameHistory} empty="Aucun ancien pseudo.">
            {(list) => (
              <div className="flex flex-wrap gap-2">
                {list.map((n) => (
                  <span key={n} className="rounded-full bg-slate-800 px-3 py-1 text-sm">{n}</span>
                ))}
              </div>
            )}
          </Guard>
        </Card>
      </div>

      <p className="text-center text-xs text-slate-500">
        Seules les données publiques de l&apos;API Roblox sont utilisées. Le statut en ligne et le Premium
        nécessitent une connexion et ne sont pas disponibles.
      </p>
    </div>
  );
}

export default function Home() {
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [profile, setProfile] = useState<Profile | null>(null);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    if (!query.trim()) return;
    setLoading(true);
    setError(null);
    try {
      const res = await fetch(`/api/roblox?q=${encodeURIComponent(query.trim())}`);
      const json = await res.json();
      if (!res.ok) {
        setProfile(null);
        setError(json.error ?? "Erreur inconnue.");
      } else {
        setProfile(json);
      }
    } catch {
      setProfile(null);
      setError("Impossible de contacter le serveur.");
    } finally {
      setLoading(false);
    }
  }

  return (
    <main className="mx-auto max-w-5xl px-4 py-10">
      <header className="mb-8 text-center">
        <h1 className="flex items-center justify-center gap-3 text-4xl font-extrabold tracking-tight">
          <Search className="h-9 w-9 text-sky-400" /> Roblox Lookup
        </h1>
        <p className="mt-2 text-slate-400">Entre un nom d&apos;utilisateur ou un ID pour voir toutes les infos du joueur.</p>
      </header>

      <form onSubmit={onSubmit} className="mx-auto mb-8 flex max-w-xl gap-2">
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Pseudo ou ID (ex : Roblox ou 1)"
          className="flex-1 rounded-xl border border-slate-700 bg-slate-900 px-4 py-3 outline-none focus:border-sky-500"
        />
        <button
          disabled={loading}
          className="flex items-center gap-2 rounded-xl bg-sky-600 px-5 py-3 font-semibold hover:bg-sky-500 disabled:opacity-50"
        >
          {loading ? <Loader2 className="h-5 w-5 animate-spin" /> : <Search className="h-5 w-5" />}
          {loading ? "Recherche…" : "Rechercher"}
        </button>
      </form>

      {error && <p className="mx-auto max-w-xl rounded-xl bg-red-500/10 px-4 py-3 text-center text-red-300">{error}</p>}
      {profile && <ProfileView key={profile.id} p={profile} />}
    </main>
  );
}
