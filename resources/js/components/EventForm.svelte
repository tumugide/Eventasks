<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import Button from '@/components/Button.svelte';
    import type { Account, AgendaEvent } from '@/types';

    type Props = { event?: AgendaEvent; accounts: Account[]; date: string; today: string; onDone: () => void };

    let { event, accounts, date, today, onDone }: Props = $props();

    // svelte-ignore state_referenced_locally
    let allDay = $state(event?.all_day ?? false);

    const field =
        'h-9 w-full rounded-lg border border-line bg-surface px-3 text-sm transition focus:border-ink-faint focus:outline-none';

    function defaultTimes(): [string, string] {
        const hour = date === today ? Math.min(new Date().getHours() + 1, 22) : 9;
        const pad = (value: number) => `${String(value).padStart(2, '0')}:00`;

        return [pad(hour), pad(hour + 1)];
    }

    const [defaultStart, defaultEnd] = defaultTimes();
</script>

<Form
    action={event ? `/calendar-events/${event.id}` : '/calendar-events'}
    method={event ? 'patch' : 'post'}
    options={{ preserveScroll: true }}
    onSuccess={onDone}
    class="flex flex-col gap-4"
>
    {#snippet children({ errors, processing })}
        {#if !event}
            <label class="flex flex-col gap-1.5">
                <span class="text-xs font-medium text-ink-muted">Calendar</span>
                <select name="account_id" class={field}>
                    {#each accounts as account (account.id)}
                        <option value={account.id}>{account.name}{account.email ? ` · ${account.email}` : ''}</option>
                    {/each}
                </select>
                {#if errors.account_id}<span class="text-xs text-danger">{errors.account_id}</span>{/if}
            </label>
        {/if}

        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-ink-muted">Title</span>
            <!-- svelte-ignore a11y_autofocus -->
            <input name="title" value={event?.title ?? ''} autofocus autocomplete="off" class={field} />
            {#if errors.title}<span class="text-xs text-danger">{errors.title}</span>{/if}
        </label>

        <div class="flex flex-col gap-2">
            <div class="grid grid-cols-[1.4fr_1fr_1fr] gap-2">
                <label class={['flex flex-col gap-1.5', allDay && 'col-span-3']}>
                    <span class="text-xs font-medium text-ink-muted">Date</span>
                    <input name="date" type="date" value={event?.date ?? date} class={field} />
                </label>
                {#if !allDay}
                    <label class="flex flex-col gap-1.5">
                        <span class="text-xs font-medium text-ink-muted">Starts</span>
                        <input name="starts" type="time" value={event?.starts ?? defaultStart} class={field} />
                    </label>
                    <label class="flex flex-col gap-1.5">
                        <span class="text-xs font-medium text-ink-muted">Ends</span>
                        <input name="ends" type="time" value={event?.ends ?? defaultEnd} class={field} />
                    </label>
                {/if}
            </div>
            {#each ['date', 'starts', 'ends'] as key (key)}
                {#if errors[key]}<span class="text-xs text-danger">{errors[key]}</span>{/if}
            {/each}
            <label class="flex w-fit items-center gap-2 text-sm text-ink-muted">
                <input type="checkbox" name="all_day" value="1" bind:checked={allDay} class="size-4 accent-ink" />
                All day
            </label>
        </div>

        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-ink-muted">Location <span class="text-ink-faint">(optional)</span></span>
            <input name="location" value={event?.location ?? ''} autocomplete="off" class={field} />
        </label>

        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-ink-muted">Notes <span class="text-ink-faint">(optional)</span></span>
            <textarea
                name="description"
                rows="3"
                class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm transition focus:border-ink-faint focus:outline-none"
                >{event?.description ?? ''}</textarea
            >
        </label>

        <div class="flex justify-end gap-1">
            <Button onclick={onDone}>Cancel</Button>
            <Button type="submit" variant="primary" disabled={processing}>
                {processing ? 'Saving' : event ? 'Save' : 'Add event'}
            </Button>
        </div>
    {/snippet}
</Form>
