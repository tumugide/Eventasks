<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import SourceDot from '@/components/SourceDot.svelte';
    import type { IssueFeed, Tracker } from '@/types';

    let { feeds }: { feeds: Record<Tracker, IssueFeed> } = $props();

    const trackers: { id: Tracker; name: string; setup: string }[] = [
        { id: 'linear', name: 'Linear', setup: 'LINEAR_API_KEY' },
        { id: 'jira', name: 'Jira', setup: 'JIRA_BASE_URL, JIRA_EMAIL, JIRA_API_TOKEN and JIRA_PROJECT_KEY' },
    ];

    const connected = $derived(trackers.filter((tracker) => feeds[tracker.id].connected));

    let chosen = $state<Tracker | null>(null);
    const tracker = $derived(chosen ?? connected[0]?.id ?? 'linear');
</script>

{#if connected.length}
    <Form action="/issues" method="post" resetOnSuccess={['title']} options={{ preserveScroll: true }}>
        {#snippet children({ errors, processing })}
            <input type="hidden" name="tracker" value={tracker} />
            <div
                class="flex h-10 items-center gap-1 rounded-lg border border-line bg-surface pr-1 pl-3 focus-within:border-ink-faint"
            >
                <input
                    name="title"
                    autocomplete="off"
                    placeholder="New issue"
                    aria-label="New issue title"
                    disabled={processing}
                    class="h-full min-w-0 flex-1 bg-transparent text-sm focus:outline-none"
                />
                {#each connected as option (option.id)}
                    <button
                        type="button"
                        onclick={() => (chosen = option.id)}
                        aria-pressed={tracker === option.id}
                        class={[
                            'flex h-7 items-center gap-1.5 rounded-md px-2 text-xs font-medium transition',
                            tracker === option.id ? 'bg-sunken text-ink' : 'text-ink-faint hover:text-ink',
                        ]}
                    >
                        <SourceDot tone={option.id} />
                        {option.name}
                    </button>
                {/each}
            </div>
            {#if errors.title}<p class="mt-1.5 text-xs text-danger">{errors.title}</p>{/if}
        {/snippet}
    </Form>
{/if}

{#each trackers as { id, name, setup } (id)}
    {@const feed = feeds[id]}
    <div class="flex flex-col gap-1">
        <h3 class="flex items-center gap-2 px-2 pt-1 text-xs font-medium text-ink-muted">
            <SourceDot tone={id} />
            {name}
            {#if feed.issues.length}<span class="text-ink-faint">{feed.issues.length}</span>{/if}
        </h3>

        {#if !feed.connected}
            <p class="px-2 text-xs text-ink-faint">Not connected. Set {setup} in <code>.env</code>.</p>
        {:else if feed.error}
            <p class="px-2 text-xs text-danger">{feed.error}</p>
        {:else if !feed.issues.length}
            <p class="px-2 text-xs text-ink-faint">Nothing assigned to you.</p>
        {:else}
            <ul>
                {#each feed.issues as issue (issue.key)}
                    <li>
                        <a
                            href={issue.url}
                            target="_blank"
                            rel="noreferrer"
                            class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-sunken"
                        >
                            <span class="w-16 shrink-0 font-mono text-[11px] text-ink-faint">{issue.key}</span>
                            <span class="min-w-0 flex-1 truncate text-sm">{issue.title}</span>
                            <span class="shrink-0 text-[11px] text-ink-muted">{issue.status}</span>
                        </a>
                    </li>
                {/each}
            </ul>
        {/if}
    </div>
{/each}
