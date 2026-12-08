<script lang="ts">
  let { size = 40, animate = false }: { size?: number; animate?: boolean } = $props();
</script>

<svg width={size} height={size} viewBox="100 100 824 824" class:animate aria-label="Presto">
  <rect x="100" y="100" width="824" height="824" rx="185" fill="#B8E548" />
  <rect x="104" y="104" width="816" height="816" rx="181" fill="none" stroke="#1E3A12" stroke-opacity=".14" stroke-width="8" />
  <g class="hole" fill="#1E3A12" stroke="#1E3A12" stroke-width="28" stroke-linejoin="round">
    <circle cx="512" cy="430" r="108" />
    <path d="M470 480h84l36 238H434z" />
  </g>
</svg>

<style>
  svg {
    display: block;
    flex: none;
  }
  .animate .hole {
    animation: breathe 1.6s var(--ease) infinite;
  }
  @keyframes breathe {
    50% {
      opacity: 0.55;
    }
  }
</style>
