<script lang="ts">
    import type { AccountColor, Tracker } from '@/types';

    let { tone, class: className }: { tone: AccountColor | Tracker; class?: string } = $props();

    const color = $derived(tone === 'linear' || tone === 'jira' ? `var(--color-${tone})` : `var(--color-source-${tone})`);
</script>

<span class={['inline-block size-2 shrink-0 rounded-full', className]} style:background-color={color} aria-hidden="true"
></span>
