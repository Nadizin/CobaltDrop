<script lang="ts">
  interface Props {
    size?: number;
    class?: string;
    label?: string;
    alt?: string;
    variant?: string;
    celebrate?: boolean;
    interactive?: boolean;
    onclick?: () => void;
  }

  let {
    size = 48,
    class: className = "",
    label = "Cobalt Drop",
    alt,
    celebrate = false,
    interactive = false,
    onclick,
  }: Props = $props();

  let markLabel = $derived(alt ?? label);
</script>

{#snippet markSvg()}
  <svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 64 64"
    width={size}
    height={size}
    class={`cd-mark ${celebrate ? "cd-mark--celebrate" : ""} ${onclick ? "" : className}`.trim()}
    role="img"
    aria-label={markLabel}
  >
    <!-- Pure monochrome rounded squircle with subtle white hairline for AMOLED and light surfaces -->
    <rect x="3" y="3" width="58" height="58" rx="16" fill="#000000" />
    <rect
      x="3.75"
      y="3.75"
      width="56.5"
      height="56.5"
      rx="15.25"
      fill="none"
      stroke="#FFFFFF"
      stroke-opacity="0.22"
      stroke-width="1.5"
    />

    <!-- Bold white smiling C arc centered at (32, 32), radius 17.6, open ±45° on right -->
    <path
      d="M 44.45 19.55 A 17.6 17.6 0 1 0 44.45 44.45"
      fill="none"
      stroke="#FFFFFF"
      stroke-width="7.2"
      stroke-linecap="round"
    />

    <!-- Minimal monochrome eyes -->
    <circle cx="28.2" cy="27.2" r="2.4" fill="#FFFFFF" />
    <circle cx="37.2" cy="27.2" r="2.4" fill="#FFFFFF" />

    <!-- Clean white smile -->
    <path
      d="M 26.8 34.4 Q 32.7 40.4 38.6 34.4"
      fill="none"
      stroke="#FFFFFF"
      stroke-width="3"
      stroke-linecap="round"
    />
  </svg>
{/snippet}

{#if onclick}
  <button
    type="button"
    class={`cd-mark-btn ${interactive ? "cd-mark-btn--interactive" : ""} ${className}`.trim()}
    aria-label={markLabel}
    {onclick}
  >
    {@render markSvg()}
  </button>
{:else}
  {@render markSvg()}
{/if}

<style>
  .cd-mark {
    display: block;
    flex-shrink: 0;
  }

  .cd-mark-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: none;
    background: transparent;
    border-radius: 16px;
    cursor: pointer;
    transition: transform var(--duration-fast, 120ms) var(--ease-out, ease-out);
  }

  .cd-mark-btn--interactive:active {
    transform: scale(0.95);
  }

  .cd-mark-btn:focus-visible {
    outline: var(--focus-ring, solid 2px #FFFFFF);
    outline-offset: 4px;
  }

  .cd-mark--celebrate {
    animation: cd-mark-bounce 600ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  @keyframes cd-mark-bounce {
    0% { transform: scale(1); }
    35% { transform: scale(1.08) rotate(-4deg); }
    70% { transform: scale(0.98) rotate(3deg); }
    100% { transform: scale(1) rotate(0deg); }
  }

  @media (prefers-reduced-motion: reduce) {
    .cd-mark-btn {
      transition: none;
    }
    .cd-mark--celebrate {
      animation: none;
    }
  }
</style>
