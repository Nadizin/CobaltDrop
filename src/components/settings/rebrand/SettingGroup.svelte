<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n";
  import SettingsIcon, { type SettingsIconName } from "./SettingsIcon.svelte";

  let {
    id,
    title,
    description,
    icon,
    advanced = false,
    open = $bindable(false),
    children,
    actions,
  }: {
    id: string;
    title: string;
    description?: string;
    icon?: SettingsIconName;
    advanced?: boolean;
    open?: boolean;
    children: Snippet;
    actions?: Snippet;
  } = $props();

  let groupId = $derived(`settings-group-${id}`);
  let regionId = $derived(`settings-group-${id}-region`);
  let region = $state<HTMLElement | null>(null);

  $effect(() => {
    const node = region;
    if (!node) return;
    const reveal = () => { open = true; };
    node.addEventListener("settings-reveal", reveal);
    return () => node.removeEventListener("settings-reveal", reveal);
  });
</script>

<section class="setting-group" class:card={!!icon} id={groupId} aria-labelledby={`${groupId}-title`} data-settings-section={id} tabindex="-1">
  <header class="setting-group-head">
    <div class="setting-group-text">
      <div class="setting-group-title-row">
        {#if icon}<span class="setting-group-glyph" aria-hidden="true"><SettingsIcon name={icon} size={18} /></span>{/if}
        <h2 id={`${groupId}-title`}>{title}</h2>
      </div>
      {#if description}<p class="setting-group-desc"><bdi>{description}</bdi></p>{/if}
    </div>
    {#if actions}<div class="setting-group-actions">{@render actions()}</div>{/if}
  </header>
  {#if advanced}
    <button
      type="button"
      class="setting-disclosure"
      aria-expanded={open}
      aria-controls={regionId}
      onclick={() => { open = !open; }}
    >
      <span class="disclosure-chevron" class:open><SettingsIcon name="chevron" size={18} /></span>
      <span>{$t(open ? "settings.rebrand.disclosure.hide_advanced" : "settings.rebrand.disclosure.show_advanced")}</span>
    </button>
    <div class="setting-group-body" id={regionId} bind:this={region} hidden={!open} data-disclosure-region>
      {@render children()}
    </div>
  {:else}
    <div class="setting-group-body" id={regionId}>
      {@render children()}
    </div>
  {/if}
</section>

<style>
  .setting-group {
    container-type: inline-size;
    min-inline-size: 0;
    padding-block: var(--space-4);
    border-block-start: 1px solid var(--separator);
  }
  .setting-group:first-of-type { border-block-start: 0; padding-block-start: 0; }
  .setting-group:focus-visible { outline: var(--focus-ring); outline-offset: 4px; border-radius: var(--radius-lg); }

  .setting-group.card, .setting-group.card:first-of-type {
    margin-block-end: 16px;
    padding: 18px 20px;
    border: 1px solid var(--content-border);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }

  .setting-group-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
  }
  .setting-group-text {
    flex: 1;
    min-inline-size: 0;
  }
  .setting-group-title-row {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .setting-group-glyph {
    flex: none;
    display: inline-flex;
    color: var(--text-dim);
  }
  h2 {
    margin: 0;
    font-size: 14px;
    line-height: 20px;
    font-weight: 600;
    color: var(--text);
    letter-spacing: -0.01em;
  }
  .setting-group-desc {
    margin: 4px 0 0;
    font-size: 12.5px;
    line-height: 18px;
    color: var(--text-muted);
    max-inline-size: 72ch;
  }
  .setting-group-actions {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .setting-group-body {
    display: flex;
    flex-direction: column;
    gap: 0;
    margin-block-start: 14px;
    min-inline-size: 0;
  }
  .setting-group-body:empty {
    margin-block-start: 0;
  }
  .setting-group-body[hidden] { display: none; }

  .setting-disclosure {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-block-size: 32px;
    margin-block-start: 10px;
    padding-inline: 6px 10px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--accent-text, var(--accent));
    font: inherit;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--duration-fast) var(--ease-out);
  }
  .setting-disclosure:hover { background: var(--fill-1); }
  .setting-disclosure:focus-visible { outline: var(--focus-ring); outline-offset: 2px; }
  .disclosure-chevron { display: inline-flex; transition: transform 160ms var(--ease-out, ease-out); }
  .disclosure-chevron.open { transform: rotate(90deg); }
  .disclosure-chevron.open:dir(rtl) { transform: rotate(-90deg); }
  :global([data-reduce-motion="true"]) .disclosure-chevron { transition: none; }
  @media (prefers-reduced-motion: reduce) { .disclosure-chevron { transition: none; } }
</style>
