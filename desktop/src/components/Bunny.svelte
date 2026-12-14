<script lang="ts" module>
  let n = 0;
</script>

<script lang="ts">
  import raw from '../assets/symbol.svg?raw';

  let { size = 64, still = false }: { size?: number; still?: boolean } = $props();
  const id = `bunny-${++n}`;
  const svg = raw.replace(/width="[\d.]+" height="[\d.]+"/, 'width="100%" height="100%" aria-hidden="true"').replaceAll('presto-sym', id);
</script>

<span class="bunny" class:still style="width:{size}px; height:{size * 1.12}px">{@html svg}</span>

<style>
  .bunny {
    display: inline-block;
    transform-origin: 50% 92%;
    animation: bob 3.2s ease-in-out infinite;
  }
  .still {
    animation: none;
  }
  @keyframes bob {
    0%,
    100% {
      transform: rotate(0) translateY(0);
    }
    30% {
      transform: rotate(-5deg) translateY(-2px);
    }
    60% {
      transform: rotate(3deg) translateY(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bunny {
      animation: none;
    }
  }
</style>
