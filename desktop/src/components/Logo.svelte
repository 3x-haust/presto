<script lang="ts">
  import raw from '../assets/symbol.svg?raw';
  let { size = 40, animate = false, halo = false }: { size?: number; animate?: boolean; halo?: boolean } = $props();
  const id = `sym${Math.random().toString(36).slice(2, 8)}`;
  const svg = raw
    .replace(/width="[\d.]+" height="[\d.]+"/, 'width="76%" height="76%" aria-hidden="true"')
    .replaceAll('presto-sym', id);
</script>

<span class="logo" class:animate class:halo style="--s:{size}px" role="img" aria-label="Presto">
  <span class="tile">{@html svg}</span>
</span>

<style>
  .logo {
    position: relative;
    display: block;
    flex: none;
    width: var(--s);
    height: var(--s);
  }
  .tile {
    position: relative;
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    border-radius: 22.5%;
    background: linear-gradient(180deg, #ffffff, #eef2ef);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.9),
      inset 0 0 0 1px rgba(16, 21, 19, 0.06),
      0 6px 18px -8px rgba(16, 21, 19, 0.25);
  }
  .tile :global(svg) {
    display: block;
  }
  @media (prefers-color-scheme: dark) {
    .tile {
      background: linear-gradient(180deg, #19201d, #0f1412);
      box-shadow:
        inset 0 1px 0 rgba(255, 255, 255, 0.08),
        inset 0 0 0 1px rgba(255, 255, 255, 0.06),
        0 8px 22px -10px rgba(0, 0, 0, 0.6);
    }
  }
  .halo::before {
    content: '';
    position: absolute;
    inset: -45%;
    border-radius: 50%;
    background:
      radial-gradient(closest-side at 30% 35%, var(--glow-d), transparent),
      radial-gradient(closest-side at 70% 40%, var(--glow-b), transparent),
      radial-gradient(closest-side at 50% 72%, var(--glow-a), transparent);
    filter: blur(18px);
    opacity: 0.9;
    pointer-events: none;
  }
  .animate {
    animation: breathe 1.6s var(--ease) infinite;
  }
  @keyframes breathe {
    50% {
      opacity: 0.6;
    }
  }
</style>
