<script lang="ts">
    const paths = {
        refresh: 'M4 12a8 8 0 0 1 13.66-5.66L20 8.68M20 4v4.68h-4.68M20 12a8 8 0 0 1-13.66 5.66L4 15.32M4 20v-4.68h4.68',
        left: 'M15 18l-6-6 6-6',
        right: 'M9 18l6-6-6-6',
        close: 'M6 6l12 12M18 6L6 18',
        arrow: 'M5 12h14M13 6l6 6-6 6',
        settings: 'M4 7h10M18 7h2M4 17h4M12 17h8M14 5v4M8 15v4',
    };

    type Props = { name: keyof typeof paths; class?: string };

    let { name, class: className }: Props = $props();
</script>

<svg
    class={['size-4 shrink-0', className]}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.75"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
>
    <path d={paths[name]} />
</svg>
