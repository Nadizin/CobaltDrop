import type { NavItem } from "$lib/nav-config";

export interface PaletteNavEntry {
  id: string;
  icon: string;
  href: string;
  labelKey?: string;
  label?: string;
  keywords: string;
}

export function paletteNavEntries(core: NavItem[]): PaletteNavEntry[] {
  return core.map((item) => ({
    id: `nav-${item.href.slice(1) || "home"}`,
    icon: item.icon,
    href: item.href,
    labelKey: item.labelKey,
    label: item.label,
    keywords: item.keywords ?? "",
  }));
}

export function searchCommands<T extends { label: string; group: string; keywords?: string }>(items: T[], query: string): T[] {
  const q = query.trim().toLowerCase();
  if (!q) return items;
  const terms = q.split(/\s+/).filter(Boolean);
  return items.filter((item) => {
    const hay = `${item.label} ${item.group} ${item.keywords ?? ""}`.toLowerCase();
    return terms.every((t) => hay.includes(t));
  });
}
