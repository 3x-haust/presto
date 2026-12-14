<script lang="ts">
  import { t } from '../lib/i18n';
  import { app } from '../lib/state.svelte';
</script>

<p class="picked">{t('pick.count', { n: app.picked.length })}</p>

<style>
  .picked {
    height: 80%;
    display: grid;
    place-items: center;
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    color: var(--fg-3);
  }
</style>
