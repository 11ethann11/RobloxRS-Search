import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "Roblox Lookup – Recherche de joueurs",
  description: "Recherche un joueur Roblox par nom d'utilisateur ou ID et affiche toutes les infos publiques.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="fr">
      <body className="bg-slate-950 text-slate-100 antialiased">{children}</body>
    </html>
  );
}
