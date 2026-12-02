const day = 24 * 60 * 60 * 1000;

/** Parses a `YYYY-MM-DD` calendar date at local noon, so adding days never trips over DST. */
export function parseDate(date: string): Date {
    const [year, month, dayOfMonth] = date.split('-').map(Number);

    return new Date(year, month - 1, dayOfMonth, 12);
}

export function formatDate(date: Date): string {
    const pad = (value: number) => String(value).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function addDays(date: string, days: number): string {
    return formatDate(new Date(parseDate(date).getTime() + days * day));
}

/** The seven dates of the Monday-to-Sunday week containing `date`. */
export function weekOf(date: string): string[] {
    const offset = (parseDate(date).getDay() + 6) % 7;

    return Array.from({ length: 7 }, (_, index) => addDays(date, index - offset));
}

export function relativeTime(timestamp: string): string {
    const minutes = Math.round((Date.now() - new Date(timestamp).getTime()) / 60000);

    if (minutes < 1) return 'just now';
    if (minutes < 60) return `${minutes} min ago`;
    if (minutes < 60 * 24) return `${Math.round(minutes / 60)} h ago`;

    return `${Math.round(minutes / (60 * 24))} d ago`;
}
