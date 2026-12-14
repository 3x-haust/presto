<script lang="ts">
  import Bunny from '../components/Bunny.svelte';
  import { t } from '../lib/i18n';
  import { app } from '../lib/state.svelte';
</script>

<div class="picked"><Bunny size={56} /><p>{t('pick.count', { n: app.picked.length })}</p></div>

<style>
  .picked {
    height: 80%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-3);
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    color: var(--fg-3);
  }
</style>
