<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    let { date }: { date: string } = $props();
</script>

<Form action="/tasks" method="post" resetOnSuccess={['title']} options={{ preserveScroll: true }}>
    {#snippet children({ errors, processing })}
        <input type="hidden" name="due_on" value={date} />
        <input
            name="title"
            autocomplete="off"
            placeholder="Add a task and press Enter"
            aria-label="New task"
            disabled={processing}
            class="h-10 w-full rounded-lg border border-line bg-surface px-3 text-sm transition focus:border-ink-faint focus:outline-none"
        />
        {#if errors.title}<p class="mt-1.5 text-xs text-danger">{errors.title}</p>{/if}
    {/snippet}
</Form>
