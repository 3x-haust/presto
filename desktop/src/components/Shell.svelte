<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children, width = 400 }: { children: Snippet; width?: number } = $props();
</script>

<div class="shell">
  <div class="drag bar"></div>
  <div class="glow g1"></div>
  <div class="glow g2"></div>
  <main style="--w:{width}px">{@render children()}</main>
</div>

<style>
  .shell {
    position: relative;
    height: 100%;
    overflow: auto;
    display: grid;
    place-items: center;
    padding: var(--sp-12) var(--sp-4) var(--sp-8);
    background: var(--bg-sidebar);
  }
  .bar {
    position: fixed;
    inset: 0 0 auto 0;
    height: var(--h-titlebar);
    z-index: 2;
  }
  .glow {
    position: fixed;
    width: 520px;
    height: 520px;
    border-radius: 50%;
    filter: blur(80px);
    opacity: 0.5;
    pointer-events: none;
  }
  .g1 {
    top: -260px;
    left: -160px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .g2 {
    bottom: -300px;
    right: -180px;
    background: color-mix(in srgb, var(--spark) 18%, transparent);
  }
  main {
    position: relative;
    z-index: 1;
    width: min(var(--w), 100%);
    display: flex;
    flex-direction: column;
    gap: var(--sp-5);
    animation: rise var(--dur-slow) var(--ease-out);
  }
</style>
