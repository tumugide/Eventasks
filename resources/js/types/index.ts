export type AccountColor = 'sky' | 'violet' | 'emerald' | 'amber' | 'rose' | 'slate';

export const accountColors: AccountColor[] = ['sky', 'violet', 'emerald', 'amber', 'rose', 'slate'];

export type CalendarProvider = 'ics' | 'google' | 'microsoft';

export type Account = {
    id: number;
    name: string;
    email: string | null;
    color: AccountColor;
    provider: CalendarProvider;
    connected: boolean;
    writable: boolean;
    synced_at: string | null;
    sync_error: string | null;
};

export type Task = {
    id: number;
    title: string;
    due_on: string;
    completed_at: string | null;
};

export type AgendaEvent = {
    id: number;
    account_id: number;
    title: string;
    location: string | null;
    description: string | null;
    url: string | null;
    all_day: boolean;
    starts_at: string;
    ends_at: string;
    time: string;
    /** The start date and HH:MM clock times in the calendar's timezone. */
    date: string;
    starts: string;
    ends: string;
};

export type Tracker = 'linear' | 'jira';

export type Issue = {
    key: string;
    title: string;
    status: string;
    url: string;
};

export type IssueFeed = {
    connected: boolean;
    issues: Issue[];
    error: string | null;
};
