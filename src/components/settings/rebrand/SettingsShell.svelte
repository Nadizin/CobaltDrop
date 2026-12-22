<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n";

  let {
    nav,
    banner,
    children,
    busy = false,
  }: {
    nav: Snippet;
    banner?: Snippet;
    children: Snippet;
    busy?: boolean;
  } = $props();
</script>

<div class="settings-shell">
  <header class="settings-header" aria-label={$t("nav.settings") as string}>
    <div class="settings-header-inner">
      {@render nav()}
    </div>
  </header>
  <div class="settings-shell-main" id="settings-main" aria-busy={busy}>
    <div class="settings-shell-content">
      {#if banner}{@render banner()}{/if}
      {@render children()}
    </div>
  </div>
</div>

<style>
  .settings-shell {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-block-size: 0;
    min-inline-size: 0;
    inline-size: 100%;
    block-size: 100%;
    background: var(--pane-bg, var(--bg));
  }

  .settings-header {
    position: sticky;
    top: 0;
    z-index: 10;
    flex-shrink: 0;
    background: var(--pane-bg, var(--bg));
    border-block-end: 1px solid var(--separator);
  }

  .settings-header-inner {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 14px;
    inline-size: 100%;
    max-inline-size: 860px;
    margin-inline: auto;
    padding: 20px 28px 14px;
  }

  .settings-shell-main {
    flex: 1;
    min-inline-size: 0;
    min-block-size: 0;
    overflow-y: auto;
    overflow-x: hidden;
    container-type: inline-size;
    container-name: settings-content;
  }

  .settings-shell-content {
    box-sizing: border-box;
    min-inline-size: 0;
    inline-size: 100%;
    max-inline-size: 860px;
    margin-inline: auto;
    padding: 24px 28px 56px;
  }

  @media (max-width: 720px) {
    .settings-header-inner {
      padding: 16px 16px 12px;
      gap: 12px;
    }
    .settings-shell-content {
      padding: 18px 16px 40px;
    }
  }

  .settings-shell-content :global(.settings-title) {
    margin: 0 0 var(--space-4);
    font-family: var(--font-display);
    font-size: 20px;
    line-height: 26px;
    font-weight: 600;
    letter-spacing: var(--track-tight, -0.02em);
    color: var(--text);
  }

  .settings-shell-content :global(.settings-title:focus-visible) {
    outline: var(--focus-ring);
    outline-offset: 4px;
    border-radius: 6px;
  }
</style>
