<script lang="ts">
    import type { Snippet } from 'svelte';

    type Props = { open: boolean; label: string; onclose: () => void; children: Snippet };

    let { open, label, onclose, children }: Props = $props();

    let dialog: HTMLDialogElement;

    $effect(() => {
        if (open && !dialog.open) dialog.showModal();
        if (!open && dialog.open) dialog.close();
    });
</script>

<!-- Clicking the backdrop closes the dialog; Escape already does natively. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
    bind:this={dialog}
    aria-label={label}
    {onclose}
    onclick={(event) => event.target === dialog && dialog.close()}
    class="m-auto w-[min(30rem,calc(100%-2rem))] rounded-card border border-line bg-surface p-0 text-ink shadow-2xl backdrop:bg-black/30"
>
    {#if open}
        <div class="flex flex-col gap-5 p-5">{@render children()}</div>
    {/if}
</dialog>
