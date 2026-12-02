<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import Button from '@/components/Button.svelte';
    import SourceDot from '@/components/SourceDot.svelte';
    import { type Account, type AccountColor, accountColors } from '@/types';

    type Props = { account?: Account; color?: AccountColor; onDone?: () => void };

    let { account, color = 'sky', onDone }: Props = $props();

    const field =
        'h-9 w-full rounded-lg border border-line bg-surface px-3 text-sm transition focus:border-ink-faint focus:outline-none';
</script>

<Form
    action={account ? `/accounts/${account.id}` : '/accounts'}
    method={account ? 'patch' : 'post'}
    resetOnSuccess={!account}
    options={{ preserveScroll: true }}
    onSuccess={() => onDone?.()}
    class="flex flex-col gap-4"
>
    {#snippet children({ errors, processing })}
        <div class="grid gap-4 sm:grid-cols-2">
            <label class="flex flex-col gap-1.5">
                <span class="text-xs font-medium text-ink-muted">Name</span>
                <input name="name" value={account?.name ?? ''} placeholder="Work 1" class={field} />
                {#if errors.name}<span class="text-xs text-danger">{errors.name}</span>{/if}
            </label>
            <label class="flex flex-col gap-1.5">
                <span class="text-xs font-medium text-ink-muted">Email <span class="text-ink-faint">(optional)</span></span>
                <input name="email" type="email" value={account?.email ?? ''} placeholder="you@work.com" class={field} />
                {#if errors.email}<span class="text-xs text-danger">{errors.email}</span>{/if}
            </label>
        </div>

        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-ink-muted">Calendar address (iCal)</span>
            <input
                name="feed_url"
                autocomplete="off"
                placeholder={account?.writable
                    ? 'Signed in. Paste an iCal address to switch to read-only.'
                    : account?.connected
                      ? 'Connected. Paste a new address to replace it.'
                      : 'https://calendar.google.com/calendar/ical/…/basic.ics'}
                class={field}
            />
            {#if errors.feed_url}<span class="text-xs text-danger">{errors.feed_url}</span>{/if}
        </label>

        <div class="flex flex-wrap items-center justify-between gap-3">
            <fieldset class="flex items-center gap-1">
                <legend class="sr-only">Color</legend>
                {#each accountColors as option (option)}
                    <label class="grid size-7 cursor-pointer place-items-center rounded-full has-checked:bg-sunken">
                        <input
                            type="radio"
                            name="color"
                            value={option}
                            checked={(account?.color ?? color) === option}
                            class="peer sr-only"
                        />
                        <SourceDot
                            tone={option}
                            class="size-3.5 ring-offset-2 ring-offset-surface peer-checked:ring-2 peer-checked:ring-ink-faint peer-focus-visible:ring-2 peer-focus-visible:ring-focus"
                        />
                        <span class="sr-only">{option}</span>
                    </label>
                {/each}
            </fieldset>

            <div class="flex items-center gap-1">
                {#if onDone && account}<Button onclick={onDone}>Cancel</Button>{/if}
                <Button type="submit" variant="primary" disabled={processing}>
                    {account ? 'Save' : 'Add account'}
                </Button>
            </div>
        </div>
    {/snippet}
</Form>
