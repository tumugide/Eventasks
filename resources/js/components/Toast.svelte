<script lang="ts">
    import { page } from '@inertiajs/svelte';

    let visible = $state(false);

    const message = $derived(typeof page.flash?.toast === 'string' ? page.flash.toast : null);

    $effect(() => {
        if (!page.flash?.toast) return;

        visible = true;
        const timer = setTimeout(() => (visible = false), 3000);

        return () => clearTimeout(timer);
    });
</script>

<div class="pointer-events-none fixed inset-x-0 bottom-6 flex justify-center" role="status" aria-live="polite">
    {#if visible && message}
        <p class="rounded-full bg-ink px-4 py-2 text-sm font-medium text-paper shadow-lg">{message}</p>
    {/if}
</div>
