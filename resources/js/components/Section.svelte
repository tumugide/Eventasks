<script lang="ts">
    import type { Snippet } from 'svelte';

    type Props = { title: string; count?: number; action?: Snippet; children: Snippet };

    let { title, count, action, children }: Props = $props();
</script>

<section class="flex flex-col gap-3">
    <header class="flex h-8 items-center justify-between gap-2">
        <h2 class="text-xs font-semibold tracking-wider text-ink-muted uppercase">
            {title}
            {#if count}<span class="ml-1 font-medium text-ink-faint">{count}</span>{/if}
        </h2>
        {@render action?.()}
    </header>
    {@render children()}
</section>
