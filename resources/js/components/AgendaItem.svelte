<script lang="ts">
    import type { Account, AgendaEvent } from '@/types';

    type Props = { event: AgendaEvent; account?: Account; onselect: () => void };

    let { event, account, onselect }: Props = $props();

    const now = Date.now();
    const isPast = $derived(!event.all_day && new Date(event.ends_at).getTime() < now);
    const isNow = $derived(
        !event.all_day && new Date(event.starts_at).getTime() <= now && new Date(event.ends_at).getTime() > now,
    );
</script>

<li>
    <button
        type="button"
        onclick={onselect}
        class={[
            'flex w-full items-stretch gap-3 rounded-lg px-2 py-2.5 text-left transition hover:bg-sunken',
            isNow && 'bg-sunken',
            isPast && 'opacity-55',
        ]}
    >
    <span class="w-24 shrink-0 pt-px text-xs text-ink-muted tabular-nums">{event.time}</span>
    <span
        class="w-[3px] shrink-0 rounded-full"
        style:background-color={`var(--color-source-${account?.color ?? 'slate'})`}
        aria-hidden="true"
    ></span>
    <div class="min-w-0 flex-1">
        <p class="truncate text-sm font-medium">{event.title}</p>
        <p class="truncate text-xs text-ink-muted">
            {account?.name ?? 'Calendar'}{#if event.location}&nbsp;· {event.location}{/if}
        </p>
    </div>
        {#if isNow}<span class="self-center text-[11px] font-semibold text-focus uppercase">Now</span>{/if}
    </button>
</li>
