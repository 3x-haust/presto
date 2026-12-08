<script lang="ts">
  let { size = 40, animate = false }: { size?: number; animate?: boolean } = $props();
</script>

<svg width={size} height={size} viewBox="100 100 824 824" class:animate aria-label="Presto">
  <defs>
    <linearGradient id="presto-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#7B6BFF" />
      <stop offset="1" stop-color="#4F3FE0" />
    </linearGradient>
    <linearGradient id="presto-shine" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity=".22" />
      <stop offset=".5" stop-color="#FFFFFF" stop-opacity="0" />
    </linearGradient>
  </defs>
  <rect x="100" y="100" width="824" height="824" rx="190" fill="url(#presto-bg)" />
  <rect x="100" y="100" width="824" height="824" rx="190" fill="url(#presto-shine)" />
  <path class="big" d="M470 250 C490 390 534 434 674 454 C534 474 490 518 470 658 C450 518 406 474 266 454 C406 434 450 390 470 250 Z" fill="#FFFFFF" />
  <path class="small" d="M686 586 C695 646 714 665 774 674 C714 683 695 702 686 762 C677 702 658 683 598 674 C658 665 677 646 686 586 Z" fill="#FFD36E" />
  <circle cx="330" cy="720" r="34" fill="#FF8A6B" />
</svg>

<style>
  svg {
    display: block;
    flex: none;
    filter: drop-shadow(0 6px 14px rgba(79, 63, 224, 0.28));
  }
  .animate .big {
    transform-origin: 470px 454px;
    animation: twinkle 2.4s var(--ease) infinite;
  }
  .animate .small {
    transform-origin: 686px 674px;
    animation: twinkle 2.4s var(--ease) 0.6s infinite;
  }
</style>
