<script lang="ts">
  import raw from '../assets/logo.svg?raw';
  let { size = 40, animate = false, halo = false }: { size?: number; animate?: boolean; halo?: boolean } = $props();
  const p = `lg${Math.random().toString(36).slice(2, 8)}`;
  const svg = raw
    .replace('viewBox="0 0 1024 1024"', 'viewBox="100 100 824 824" width="100%" height="100%" aria-label="Presto"')
    .replace(/id="([^"]+)"/g, `id="${p}$1"`)
    .replace(/url\(#([^)]+)\)/g, `url(#${p}$1)`);
</script>

<span class="logo" class:animate class:halo style="--s:{size}px">{@html svg}</span>

<style>
  .logo {
    position: relative;
    display: block;
    flex: none;
    width: var(--s);
    height: var(--s);
  }
  .logo :global(svg) {
    position: relative;
    display: block;
  }
  .halo::before {
    content: '';
    position: absolute;
    inset: -45%;
    border-radius: 50%;
    background:
      radial-gradient(closest-side at 30% 35%, var(--glow-d), transparent),
      radial-gradient(closest-side at 70% 40%, var(--glow-b), transparent),
      radial-gradient(closest-side at 50% 72%, var(--glow-c), transparent);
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
