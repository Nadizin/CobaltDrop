<script lang="ts">
  import CobaltdropMark from "#components/shell/CobaltdropMark.svelte";
</script>

<div class="about-page">
  <div class="about-hero">
    <CobaltdropMark size={64} />
    <div>
      <h1>Cobalt Drop</h1>
      <p class="version">
        <span>v0.1.0</span>
        <span>GPL-3.0</span>
      </p>
    </div>
  </div>

  <p class="lead">
    Lightweight, cross-platform media and course downloader focused on speed, reliability, and zero bloat.
  </p>

  <section class="about-card">
    <h2>Download Engines</h2>
    <ul>
      <li><strong>yt-dlp</strong> — video and audio extraction from 1,800+ websites</li>
      <li><strong>FFmpeg &amp; ffprobe</strong> — merging, remuxing, audio extraction, and metadata</li>
      <li><strong>gallery-dl</strong> — image galleries and albums</li>
      <li><strong>aria2</strong> — fast multi-connection direct downloads</li>
      <li><strong>Network Capture</strong> — intercept videos, audio, and files directly from authenticated browser pages</li>
    </ul>
  </section>

  <section class="about-card">
    <h2>License &amp; Usage</h2>
    <p>
      Cobalt Drop is licensed under the <strong>GNU General Public License v3.0 (GPL-3.0)</strong>,
      built specifically for fast, focused media and course downloading without unnecessary extras.
    </p>
    <p class="muted">
      Cobalt Drop only downloads media that your own session can already access. It does not bypass DRM or paywalls.
    </p>
  </section>
</div>

<style>
  .about-page {
    max-width: 720px;
    margin: 0 auto;
    padding: var(--space-6, 28px) var(--space-5, 20px) var(--space-7, 40px);
    display: flex;
    flex-direction: column;
    gap: var(--space-5, 20px);
  }

  .about-hero {
    display: flex;
    align-items: center;
    gap: var(--space-4, 16px);
  }

  h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-2xl, 26px);
    font-weight: var(--display-weight, 700);
    letter-spacing: var(--track-tight, -0.022em);
    color: var(--text);
  }

  .version {
    margin: 4px 0 0;
    display: flex;
    align-items: center;
    gap: var(--space-3, 12px);
    color: var(--text-muted);
    font-size: var(--text-sm, 12px);
    font-variant-numeric: tabular-nums;
  }

  .lead {
    margin: 0;
    font-size: var(--text-md, 15px);
    line-height: 1.5;
    color: var(--text-muted);
  }

  .about-card {
    background: var(--surface);
    border: var(--hairline, 1px) solid var(--content-border);
    border-radius: var(--radius-lg, 14px);
    padding: var(--space-4, 16px) var(--space-5, 20px);
    display: flex;
    flex-direction: column;
    gap: var(--space-2, 8px);
  }

  .about-card h2 {
    margin: 0;
    font-size: var(--text-md, 15px);
    font-weight: 600;
    color: var(--text);
  }

  .about-card ul {
    margin: 0;
    padding-inline-start: 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: var(--text-base, 13px);
    line-height: 1.5;
    color: var(--text);
  }

  .about-card p {
    margin: 0;
    font-size: var(--text-base, 13px);
    line-height: 1.55;
    color: var(--text);
  }

  .muted {
    color: var(--text-muted);
    font-size: var(--text-sm, 12px);
  }
</style>
