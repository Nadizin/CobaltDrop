<script lang="ts">
  import { goto } from "$app/navigation";
  import { t } from "$lib/i18n";
  import { SETTINGS_CATEGORIES, CATEGORY_LABEL_KEYS, settingsHref, type SettingsCategory } from "$lib/settings-navigation";
  import SettingsIcon from "./SettingsIcon.svelte";

  let {
    active,
    searching = false,
    onNavigate,
  }: {
    active: SettingsCategory;
    searching?: boolean;
    onNavigate?: () => void;
  } = $props();

  function onSelect(e: Event) {
    const tab = (e.target as HTMLSelectElement).value as SettingsCategory;
    onNavigate?.();
    void goto(settingsHref(tab), { reset: false }).then(() => scrollTo(0, 0));
  }
</script>

<nav class="settings-nav" aria-label={$t("settings.rebrand.title")}>
  <ul>
    {#each SETTINGS_CATEGORIES as tab (tab)}
      {@const current = !searching && active === tab}
      <li>
        <a
          class="settings-nav-link"
          class:active={current}
          href={settingsHref(tab)}
          aria-current={current ? "page" : undefined}
          onclick={() => onNavigate?.()}
        >
          <SettingsIcon name={tab} size={18} />
          <span class="settings-nav-label">{$t(CATEGORY_LABEL_KEYS[tab])}</span>
        </a>
      </li>
    {/each}
  </ul>
</nav>

<div class="settings-nav-select">
  <label for="settings-nav-select">{$t("settings.rebrand.title")}</label>
  <select id="settings-nav-select" class="select" value={active} onchange={onSelect}>
    {#each SETTINGS_CATEGORIES as tab (tab)}
      <option value={tab}>{$t(CATEGORY_LABEL_KEYS[tab])}</option>
    {/each}
  </select>
</div>

<style>
  .settings-nav {
    min-inline-size: 0;
  }

  .settings-nav ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .settings-nav ul::-webkit-scrollbar {
    display: none;
  }

  .settings-nav-link {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    block-size: 34px;
    padding: 0 13px;
    border-radius: var(--radius-md);
    color: var(--text-muted);
    text-decoration: none;
    font-size: 13px;
    font-weight: 500;
    line-height: 1;
    white-space: nowrap;
    transition:
      background var(--duration-fast) var(--ease-out),
      color var(--duration-fast) var(--ease-out);
  }

  @media (hover: hover) {
    .settings-nav-link:hover:not(.active) {
      background: var(--fill-1);
      color: var(--text);
    }
  }

  .settings-nav-link.active {
    background: var(--nav-active-bg, var(--accent));
    color: var(--nav-active-text, var(--on-accent));
    font-weight: 600;
    box-shadow: var(--nav-active-shadow, none);
  }

  .settings-nav-link:focus-visible {
    outline: var(--focus-ring);
    outline-offset: 2px;
  }

  .settings-nav-label {
    white-space: nowrap;
  }

  .settings-nav-select {
    display: none;
  }

  .settings-nav-select label {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .settings-nav-select select {
    inline-size: 100%;
    min-block-size: 34px;
  }

  @media (max-width: 520px) {
    .settings-nav {
      display: none;
    }
    .settings-nav-select {
      display: block;
    }
  }
</style>
