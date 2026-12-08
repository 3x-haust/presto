<script lang="ts">
  import type { Snippet } from 'svelte';
  import { inTauri } from '../lib/api';
  let { children, width = 400 }: { children: Snippet; width?: number } = $props();
  const fakeChrome = !inTauri && new URLSearchParams(location.search).get('chrome') !== '0';
</script>

<div class="shell">
  <div class="drag bar"></div>
  {#if fakeChrome}<div class="lights" aria-hidden="true"><i></i><i></i><i></i></div>{/if}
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
  .lights {
    position: fixed;
    top: 16px;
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
    background: var(--bg-elev);
    box-shadow: 0 0 0 1px var(--border);
  }
  main {
    position: relative;
    z-index: 1;
    width: min(var(--w), 100%);
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    animation: fade-in var(--dur-slow) var(--ease-out);
  }
</style>
