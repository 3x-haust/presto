<script lang="ts">
  import { onMount } from 'svelte';
  import Logo from '../components/Logo.svelte';
  import { inTauri, on } from '../lib/api';

  const q = new URLSearchParams(location.search);
  let from = $state<[number, number]>([Number(q.get('fx') ?? 90), Number(q.get('fy') ?? 160)]);
  let to = $state<[number, number]>([Number(q.get('tx') ?? 520), Number(q.get('ty') ?? 300)]);
  let paused = $state(false);
  let run = $state(0);

  const path = $derived.by(() => {
    const [x0, y0] = from;
    const [x1, y1] = to;
    const cx = (x0 + x1) / 2;
    const cy = Math.min(y0, y1) - 60;
    return `path('M ${x0} ${y0} Q ${cx} ${cy} ${x1} ${y1}')`;
  });

  onMount(() => {
    document.documentElement.style.background = 'transparent';
    document.body.style.background = 'transparent';
    if (!inTauri) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const offs: (() => void)[] = [];
    on('ghost', (p: { from: [number, number]; to: [number, number] }) => {
      if (p.from[0] === from[0] && p.from[1] === from[1] && p.to[0] === to[0] && p.to[1] === to[1]) return;
      from = p.from;
      to = p.to;
      run++;
    }).then((f) => offs.push(f));
    on('ghost-pause', () => {
      paused = true;
      clearTimeout(timer);
      timer = setTimeout(() => ((paused = false), run++), 6000);
    }).then((f) => offs.push(f));
    return () => offs.forEach((f) => f());
  });
</script>

{#if !paused}
  {#key run}
    <div class="ghost" style="offset-path: {path}">
      <span class="icon"><Logo size={56} /></span>
      <svg class="hand" width="20" height="24" viewBox="0 0 18 22" aria-hidden="true"><path d="M2 1.5v16.2l4.3-4.1 2.8 6.6 2.9-1.2-2.8-6.5h6z" fill="#111" stroke="#fff" stroke-width="1.4" stroke-linejoin="round" /></svg>
    </div>
  {/key}
{/if}

<style>
  :global(html),
  :global(body),
  :global(#app) {
    background: transparent !important;
    overflow: hidden;
  }
  .ghost {
    position: fixed;
    left: 0;
    top: 0;
    offset-rotate: 0deg;
    offset-anchor: 50% 50%;
    pointer-events: none;
    animation: carry 2.8s cubic-bezier(0.45, 0, 0.25, 1) infinite;
  }
  .icon {
    display: grid;
    opacity: 0.75;
    filter: drop-shadow(0 8px 16px rgba(0, 0, 0, 0.35));
  }
  .hand {
    position: absolute;
    left: 30px;
    top: 30px;
  }
  @keyframes carry {
    0% {
      offset-distance: 0%;
      opacity: 0;
      scale: 1;
    }
    10% {
      offset-distance: 0%;
      opacity: 1;
      scale: 1.06;
    }
    70% {
      offset-distance: 100%;
      opacity: 1;
      scale: 1;
    }
    85% {
      offset-distance: 100%;
      opacity: 1;
      scale: 0.92;
    }
    100% {
      offset-distance: 100%;
      opacity: 0;
      scale: 0.92;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .ghost {
      animation-duration: 6s;
    }
  }
</style>
