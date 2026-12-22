<script lang="ts">
  import "../app.css";
  import "$lib/style/queue-kinds.css";
  import { page } from "$app/state";
  import { isMac } from "$lib/platform";
  import { afterNavigate, goto } from "$app/navigation";
  import { holdFocusUntilNavigated, releaseFocusAfterNavigation } from "$lib/settings-navigation";
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { syncDocumentHiddenClass } from "$lib/visibility";
  import { initDownloadListener } from "$lib/stores/download-listener";
  import { getCounts } from "$lib/stores/download-store.svelte";
  import {
    getSettings,
    getSettingsLoadState,
    loadSettings,
    updateSettings,
    setSettingsLocaleApplier,
    startSettingsSync,
  } from "$lib/stores/settings-store.svelte";
  import { queueExternalPrefill, type ExternalUrlEvent } from "$lib/stores/external-url-store.svelte";
  import Toast from "#components/toast/Toast.svelte";
  import AppSidebar from "#components/shell/AppSidebar.svelte";
  import AppToolbar from "#components/shell/AppToolbar.svelte";
  import CommandPalette from "#components/shell/CommandPalette.svelte";
  import DownloadStatusBar from "#components/download/DownloadStatusBar.svelte";
  import { shellLayout } from "$lib/stores/shell-layout.svelte";
  import { isCommandPaletteOpen, setCommandPaletteItems } from "$lib/stores/command-palette-store.svelte";
  import { refreshUpdateInfo } from "$lib/stores/update-store.svelte";
  import { startClipboardMonitor, stopClipboardMonitor, onClipboardUrl } from "$lib/stores/clipboard-monitor";
  import { readText } from "@tauri-apps/plugin-clipboard-manager";
  import { getChangelogVisible, initChangelog } from "$lib/stores/changelog-store.svelte";
  import { createModalTriggers } from "$lib/shell/modal-triggers.svelte";
  import { needsOnboarding } from "$lib/stores/onboarding-store.svelte";
  import { getMissingEngineTools, refreshEngineStatus } from "$lib/stores/dependency-store.svelte";
  import { installationError } from "$lib/engine-dependencies";
  import { showToast } from "$lib/stores/toast-store.svelte";
  import { rawTranslations, t, locale, isRtlLocale, loadTranslations } from "$lib/i18n";
  import { trayStrings } from "$lib/tray-strings";
  import { get } from "svelte/store";
  import { visibleCoreNav } from "$lib/nav-config";
  import { paletteNavEntries } from "$lib/command-palette-nav";
  import type { Snippet } from "svelte";

  holdFocusUntilNavigated();
  afterNavigate(() => { setTimeout(releaseFocusAfterNavigation, 0); });

  onMount(() => {
    const stopHidden = syncDocumentHiddenClass();
    document.documentElement.setAttribute("data-shell", "mac");
    document.documentElement.setAttribute("data-platform", isMac() ? "macos" : "other");
    return () => {
      stopHidden();
    };
  });

  onMount(() => {
    setSettingsLocaleApplier(async (language) => {
      await loadTranslations(language, page.url.pathname);
      locale.set(language);
    });
    const stopSync = startSettingsSync();
    return () => { stopSync(); setSettingsLocaleApplier(null); };
  });

  let coreNavItems = $derived(visibleCoreNav());
  let primaryNav = $derived(coreNavItems.filter((item) => item.group === "primary"));
  let appNav = $derived(coreNavItems.filter((item) => item.group === "app"));

  let engineDismissed = $state(false);
  let missingTools = $derived(getMissingEngineTools());
  let engineInstalling = $state(false);

  async function installEngine() {
    if (engineInstalling) return;
    engineInstalling = true;
    try {
      const deps = await refreshEngineStatus();
      if (!deps) {
        showToast("error", get(t)("settings.dependencies.load_failed"));
        return;
      }
      for (const { name, installed } of deps) {
        if (installed) continue;
        try {
          await invoke("install_dependency", { name });
        } catch (e) {
          showToast("error", installationError(name, e, get(t), false, isMac()));
        }
      }
    } catch {
      showToast("error", get(t)("settings.dependencies.load_failed"));
    } finally {
      await refreshEngineStatus();
      engineInstalling = false;
    }
  }

  let showOnboarding = $derived(needsOnboarding());
  let counts = $derived(getCounts());
  let badgeLabel = $derived(counts.badge > 99 ? "99+" : String(counts.badge));
  let settings = $derived(getSettings());

  let lastSyncedLocaleKey = "";
  $effect(() => {
    const lang = $locale || "pt";
    const dict = $rawTranslations;
    const loaded = Boolean(dict && lang in dict);
    const key = `${lang}:${loaded}`;
    if (!loaded || key === lastSyncedLocaleKey) return;
    lastSyncedLocaleKey = key;
    const timer = setTimeout(() => {
      const trayPayload = trayStrings(dict, lang);
      invoke("sync_tray_strings", { strings: trayPayload }).catch(() => {});
    }, 0);
    return () => clearTimeout(timer);
  });

  let isCoreRoute = $derived(
    page.url.pathname === "/" ||
    page.url.pathname.startsWith("/downloads") ||
    page.url.pathname.startsWith("/global") ||
    page.url.pathname.startsWith("/courses") ||
    page.url.pathname.startsWith("/settings") ||
    page.url.pathname.startsWith("/about"),
  );

  let isFlushRoute = $derived(
    page.url.pathname === "/" ||
    page.url.pathname.startsWith("/downloads") ||
    page.url.pathname.startsWith("/settings"),
  );

  let DebugPanel = $state<any>(null);
  let OnboardingWizard = $state<any>(null);
  let ChangelogDialog = $state<any>(null);
  let ConfirmCloseDialog = $state<any>(null);
  let ShortcutsDialog = $state<any>(null);
  let LegalDialog = $state<any>(null);
  let RecoveryDialog = $state<any>(null);

  const modalTriggers = createModalTriggers({
    getPathname: () => page.url.pathname,
    navigate: (href) => { void goto(href); },
    wmbEnabled: () => false,
    telegramEnabled: () => false,
  });

  let loadingModals = new Set<string>();
  function ensureModal(key: string, loader: () => Promise<{ default: any }>, assign: (c: any) => void) {
    if (loadingModals.has(key)) return;
    loadingModals.add(key);
    loader()
      .then((m) => assign(m.default))
      .catch(() => loadingModals.delete(key));
  }

  $effect(() => {
    if (showOnboarding && !OnboardingWizard) {
      ensureModal("onboarding", () => import("#components/onboarding/OnboardingWizard.svelte"), (c) => { OnboardingWizard = c; });
    }
    if (getChangelogVisible() && !ChangelogDialog) {
      ensureModal("changelog", () => import("#components/dialog/ChangelogDialog.svelte"), (c) => { ChangelogDialog = c; });
    }
    if (settings?.onboarding_completed && !settings?.legal_acknowledged && !LegalDialog) {
      ensureModal("legal", () => import("#components/dialog/LegalDialog.svelte"), (c) => { LegalDialog = c; });
    }
    if (modalTriggers.state.confirmCloseRequested && !ConfirmCloseDialog) {
      ensureModal("confirmClose", () => import("#components/dialog/ConfirmCloseDialog.svelte"), (c) => { ConfirmCloseDialog = c; });
    }
    if (modalTriggers.state.shortcutsRequested && !ShortcutsDialog) {
      ensureModal("shortcuts", () => import("#components/dialog/ShortcutsDialog.svelte"), (c) => { ShortcutsDialog = c; });
    }
    if (modalTriggers.state.recoveryRequested && !RecoveryDialog) {
      ensureModal("recovery", () => import("#components/dialog/RecoveryDialog.svelte"), (c) => { RecoveryDialog = c; });
    }
  });

  function handleExternalUrlEvent(event: Omit<ExternalUrlEvent, "id">) {
    if (event.action === "prefill") {
      queueExternalPrefill(event);
      showToast("info", $t("toast.external_url_ready"));
      if (page.url.pathname !== "/") {
        goto("/");
      }
      return;
    }

    if (event.action === "helper") {
      goto(`/global?helper=${encodeURIComponent(event.url)}`);
      return;
    }

    if (event.action === "queued") {
      showToast("success", $t("toast.external_url_queued"));
    }
  }

  onMount(() => {
    let disposed = false;
    let stopDownloads: (() => void) | undefined;
    initDownloadListener().then((stop) => {
      if (disposed) stop(); else stopDownloads = stop;
    }).catch(() => {});

    if (!getSettings()) {
      let attempts = 0;
      const retry = () => {
        if (disposed || getSettings() || attempts >= 5) return;
        if (getSettingsLoadState().kind === "loading") { setTimeout(retry, 1000); return; }
        attempts += 1;
        loadSettings().catch(() => setTimeout(retry, 1000 * attempts));
      };
      setTimeout(retry, 500);
    }

    const stopModalTriggers = modalTriggers.start();
    if (import.meta.env.DEV) {
      import("#components/debug/DebugPanel.svelte").then((m) => {
        DebugPanel = m.default;
      });
    }

    void refreshEngineStatus();
    refreshUpdateInfo();
    initChangelog();

    let unlistenExternalUrl: (() => void) | null = null;
    listen<Omit<ExternalUrlEvent, "id">>("external-url", (event) => {
      handleExternalUrlEvent(event.payload);
    }).then((un) => {
      if (disposed) { un(); return; }
      unlistenExternalUrl = un;
    });

    return () => {
      disposed = true;
      stopModalTriggers();
      stopDownloads?.();
      if (unlistenExternalUrl) unlistenExternalUrl();
    };
  });

  function buildCommandPaletteItems() {
    const tt = get(t);
    const group = tt("command_palette.group_nav");
    const entries = paletteNavEntries(visibleCoreNav());
    const navItems = entries.map((entry) => ({
      id: entry.id,
      icon: entry.icon,
      label: entry.label ?? tt(entry.labelKey ?? ""),
      group,
      keywords: entry.keywords,
      action: () => goto(entry.href),
    }));
    setCommandPaletteItems([
      ...navItems,
      {
        id: "action-paste",
        label: tt("command_palette.action_paste"),
        group: tt("command_palette.group_action"),
        keywords: "url link add download clipboard prefill",
        action: async () => {
          const text = (await readText().catch(() => null))?.trim();
          if (!text) {
            showToast("info", tt("toast.clipboard_empty") as string);
            return;
          }
          queueExternalPrefill({ action: "prefill", url: text, source: "clipboard" });
          goto("/");
        },
      },
    ]);
  }

  let clipboardDetection = $derived(!!settings?.download.clipboard_detection);

  $effect(() => {
    if (!clipboardDetection) {
      stopClipboardMonitor();
      return;
    }
    const offClipboardUrl = onClipboardUrl((clipboardUrl) => {
      queueExternalPrefill({ action: "prefill", url: clipboardUrl, source: "clipboard" });
      showToast("info", $t("toast.clipboard_url_detected") as string);
      if (page.url.pathname !== "/") {
        goto("/");
      }
    });
    startClipboardMonitor();
    return () => {
      offClipboardUrl();
      stopClipboardMonitor();
    };
  });

  $effect(() => {
    document.documentElement.setAttribute("dir", isRtlLocale($locale) ? "rtl" : "ltr");
    document.documentElement.setAttribute("lang", $locale || "pt");
  });

  $effect(() => {
    if (!isCommandPaletteOpen()) return;
    void $locale;
    buildCommandPaletteItems();
  });

  let sidebarCollapsed = $derived(getSettings()?.appearance?.sidebar_collapsed ?? false);

  $effect(() => {
    document.documentElement.setAttribute("data-sidebar", sidebarCollapsed ? "collapsed" : "expanded");
  });

  function toggleSidebar() {
    updateSettings({ appearance: { sidebar_collapsed: !sidebarCollapsed } }).catch(() => {});
  }

  let { children }: { children: Snippet } = $props();
</script>

<div class="shell" data-reduce-motion={settings?.accessibility?.reduce_motion} data-reduce-transparency={settings?.accessibility?.reduce_transparency}>
  <AppSidebar {primaryNav} {appNav} {badgeLabel} badgeCount={counts.badge} collapsed={sidebarCollapsed} onToggleCollapsed={toggleSidebar} />

  <div class="shell-body" style:--shell-bottom-inset={`${shellLayout.bottomInset}px`}>
    <AppToolbar />

    {#if missingTools.length > 0 && !engineDismissed}
      <div class="ytdlp-banner" role="alert">
        <span class="ytdlp-banner-text">
          {#if missingTools.length === 1}
            <bdi dir="ltr">{missingTools[0]}</bdi> · {$t("settings.dependencies.status_missing")}
          {:else}
            {$t("ytdlp_missing_banner.text")}
          {/if}
        </span>
        <div class="ytdlp-banner-actions">
          <button type="button" class="ytdlp-banner-link" onclick={installEngine} disabled={engineInstalling}>
            {#if engineInstalling}<span class="spinner"></span>{/if}
            {$t(engineInstalling ? "ytdlp_missing_banner.installing" : "ytdlp_missing_banner.install")}
          </button>
          <a href="/settings?tab=advanced&section=dependencies" class="btn btn-ghost btn-sm">
            {$t("ytdlp_missing_banner.open_settings")}
          </a>
          <button
            type="button"
            class="ytdlp-banner-close"
            onclick={() => (engineDismissed = true)}
            aria-label={$t("ytdlp_missing_banner.dismiss") as string}
          >
            ✕
          </button>
        </div>
      </div>
    {/if}

    <main id="main-content" class="content">
      <div class="mac-pane" class:mac-pane--flush={isFlushRoute}>
        {#if isCoreRoute}
          <div class="core-shell" class:core-shell--flush={isFlushRoute}>
            {@render children()}
          </div>
        {:else}
          <div class="mac-pane-scroll">
            {@render children()}
          </div>
        {/if}
      </div>
    </main>

    <DownloadStatusBar />
  </div>
</div>

<Toast />
<CommandPalette />

{#if showOnboarding && OnboardingWizard}
  <OnboardingWizard />
{/if}
{#if DebugPanel}
  <DebugPanel />
{/if}
{#if ChangelogDialog}
  <ChangelogDialog />
{/if}
{#if ConfirmCloseDialog}
  <ConfirmCloseDialog
    initialOpen={modalTriggers.state.confirmCloseRequested}
    initialActiveCount={modalTriggers.state.confirmCloseCount}
  />
{/if}
{#if ShortcutsDialog}
  <ShortcutsDialog bind:isOpen={modalTriggers.state.shortcutsOpen} />
{/if}
{#if LegalDialog}
  <LegalDialog />
{/if}
{#if RecoveryDialog}
  <RecoveryDialog />
{/if}

<style>
  .shell {
    display: flex;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
  }

  .shell-body {
    padding-block-end: var(--shell-bottom-inset, 0px);
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100vh;
    overflow: hidden;
  }

  .content {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .core-shell {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    width: 100%;
    margin: 0;
    overflow-y: auto;
  }

  .core-shell--flush {
    padding: 0;
    overflow: hidden;
  }

  .ytdlp-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin: 0 var(--pane-inset) var(--space-2) 0;
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    background: color-mix(in srgb, var(--warning) 16%, var(--pane-bg));
    color: var(--text);
    border-radius: var(--radius-lg);
    box-shadow: inset 0 0 0 var(--hairline) color-mix(in srgb, var(--warning) 40%, transparent);
    font-size: var(--text-base);
  }

  .ytdlp-banner-text {
    flex: 1;
    font-weight: 500;
  }

  .ytdlp-banner-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .ytdlp-banner-link {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 24px;
    border: none;
    font-family: inherit;
    cursor: pointer;
    font-size: var(--text-sm);
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--cta);
    color: var(--on-cta);
    text-decoration: none;
    font-weight: 600;
    box-shadow: none;
  }

  .ytdlp-banner-link:disabled {
    opacity: 0.7;
    cursor: default;
  }

  .ytdlp-banner-close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    background: none;
    border: none;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    cursor: pointer;
    padding: 0;
  }
</style>
