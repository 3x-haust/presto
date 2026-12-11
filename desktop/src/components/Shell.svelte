<script lang="ts">
  import type { Snippet } from 'svelte';
  import { platform } from '../lib/platform';
  import { inTauri } from '../lib/api';
  let { children, width = 400 }: { children: Snippet; width?: number } = $props();
  const fakeChrome = !inTauri && platform === 'mac' && new URLSearchParams(location.search).get('chrome') !== '0';
</script>

<div class="shell glow">
  <div class="drag bar"></div>
  {#if fakeChrome}<div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>{/if}
  <main style="--w:{width}px">{@render children()}</main>
</div>

<style>
  .shell {
    position: relative;
    height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    padding: var(--sp-12) var(--sp-6) var(--sp-10);
  }
  .bar {
    position: fixed;
    inset: 0 0 auto 0;
    height: var(--h-titlebar);
    z-index: 2;
  }
  .lights {
    position: fixed;
    top: 26px;
    left: 14px;
    z-index: 3;
    display: flex;
    gap: 8px;
  }
  .lights i {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #ff5f57;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.15);
  }
  .lights i:nth-child(2) {
    background: #febc2e;
  }
  .lights i:nth-child(3) {
    background: #28c840;
  }
  main :global(.card) {
    border-radius: var(--r-2xl);
    background: color-mix(in srgb, var(--bg-panel) 84%, transparent);
    backdrop-filter: blur(24px) saturate(1.3);
    -webkit-backdrop-filter: blur(24px) saturate(1.3);
    box-shadow: var(--panel-shadow);
  }
  main :global(.head) {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: var(--sp-2);
  }
  main :global(.head h1) {
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-display);
    line-height: var(--lh-tight);
  }
  main :global(.head p) {
    max-width: 380px;
    color: var(--fg-2);
    font-size: 15px;
    line-height: 1.5;
    text-wrap: pretty;
    word-break: keep-all;
  }
  main {
    position: relative;
    z-index: 1;
    width: min(var(--w), 100%);
    margin: auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-5);
  }
  main > :global(*) {
    animation: step-in 420ms var(--ease-out) both;
  }
  main > :global(*:nth-child(2)) {
    animation-delay: 40ms;
  }
  main > :global(*:nth-child(3)) {
    animation-delay: 80ms;
  }
  main > :global(*:nth-child(n + 4)) {
    animation-delay: 120ms;
  }
  @keyframes step-in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
