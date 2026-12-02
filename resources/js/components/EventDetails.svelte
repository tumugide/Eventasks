<script lang="ts">
    import { page, router } from '@inertiajs/svelte';
    import Button from '@/components/Button.svelte';
    import SourceDot from '@/components/SourceDot.svelte';
    import { parseDate } from '@/lib/dates';
    import type { Account, AgendaEvent } from '@/types';

    type Props = { event: AgendaEvent; account?: Account; onEdit: () => void; onDone: () => void };

    let { event, account, onEdit, onDone }: Props = $props();

    let deleting = $state(false);

    const source = $derived(
        account?.provider === 'google' ? 'Google Calendar' : account?.provider === 'microsoft' ? 'Outlook' : null,
    );
    const error = $derived(page.props.errors?.title ?? page.props.errors?.account_id);

    function remove() {
        if (!confirm(`Delete “${event.title}” from ${account?.name ?? 'its calendar'}?`)) return;

        router.delete(`/calendar-events/${event.id}`, {
            preserveScroll: true,
            onStart: () => (deleting = true),
            onFinish: () => (deleting = false),
            onSuccess: (page) => {
                if (!Object.keys(page.props.errors ?? {}).length) onDone();
            },
        });
    }
</script>

<div class="flex flex-col gap-1">
    <p class="flex items-center gap-2 text-xs font-medium text-ink-muted">
        <SourceDot tone={account?.color ?? 'slate'} />
        {account?.name ?? 'Calendar'}
    </p>
    <h2 class="text-xl font-semibold tracking-tight">{event.title}</h2>
    <p class="text-sm text-ink-muted">
        {parseDate(event.date).toLocaleDateString(undefined, { weekday: 'long', month: 'long', day: 'numeric' })}
        · {event.time}
    </p>
</div>

{#if event.location || event.description}
    <dl class="flex flex-col gap-3 text-sm">
        {#if event.location}
            <div>
                <dt class="text-xs font-medium text-ink-faint">Location</dt>
                <dd>{event.location}</dd>
            </div>
        {/if}
        {#if event.description}
            <div>
                <dt class="text-xs font-medium text-ink-faint">Notes</dt>
                <dd class="max-h-48 overflow-y-auto whitespace-pre-line text-ink-muted">{event.description}</dd>
            </div>
        {/if}
    </dl>
{/if}

{#if error}<p class="text-xs text-danger">{error}</p>{/if}

<div class="flex flex-wrap items-center justify-between gap-2 border-t border-line pt-4">
    {#if event.url}
        <a href={event.url} target="_blank" rel="noreferrer" class="text-xs text-ink-muted underline hover:text-ink">
            Open in {source ?? 'calendar'}
        </a>
    {:else}
        <span></span>
    {/if}

    {#if account?.writable}
        <div class="flex gap-1">
            <Button variant="danger" onclick={remove} disabled={deleting}>{deleting ? 'Deleting' : 'Delete'}</Button>
            <Button variant="primary" onclick={onEdit}>Edit</Button>
        </div>
    {:else}
        <p class="text-xs text-ink-faint">Read-only. Connect this account with Google or Microsoft to edit.</p>
    {/if}
</div>
