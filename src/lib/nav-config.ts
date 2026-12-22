export interface NavItem {
  href: string;
  labelKey?: string;
  label?: string;
  icon: string;
  group: "primary" | "app" | "secondary";
  badge?: "downloads";
  order?: number;
  pinned?: boolean;
  keywords?: string;
}

export const CORE_NAV_ITEMS: NavItem[] = [
  { href: "/", labelKey: "nav.home", icon: "home", group: "primary", order: 10, keywords: "index main start inicio início paste url colar baixar download" },
  { href: "/downloads", labelKey: "nav.downloads", icon: "downloads", group: "primary", badge: "downloads", order: 20, keywords: "queue fila active history histórico speed velocidade pause resume" },
  { href: "/global", labelKey: "nav.global", icon: "global", group: "primary", order: 25, keywords: "network rede captura capture forced forçado sniff stream browser navegador site login cookies" },
  { href: "/settings", labelKey: "nav.settings", icon: "settings", group: "app", order: 40, keywords: "preferences options config configurações theme tema cookies extension extensão speed velocidade subtitles legendas language idioma" },
  { href: "/about", labelKey: "nav.about", icon: "info", group: "app", order: 50, keywords: "about sobre info version license gpl cobalt drop" },
];

export function visibleCoreNav(_opts: { downloadsOnly?: boolean } = {}): NavItem[] {
  return CORE_NAV_ITEMS;
}

export const NAV_ALIASES: Record<string, string[]> = {
  "/global": ["/courses"],
};

function onRoute(path: string, href: string): boolean {
  return path === href || (href !== "/" && path.startsWith(`${href}/`));
}

export function usesSidebarDrawer(path: string, width: number): boolean {
  return width <= 860 || (width < 1180 && onRoute(path, "/settings"));
}

export function activeNavHref(items: NavItem[], path: string): string | null {
  const direct = items.find((item) => onRoute(path, item.href));
  if (direct) return direct.href;
  const viaAlias = items.find((item) => (NAV_ALIASES[item.href] ?? []).some((alias) => onRoute(path, alias)));
  return viaAlias?.href ?? null;
}
