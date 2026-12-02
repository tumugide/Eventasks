export type AccountColor = 'sky' | 'violet' | 'emerald' | 'amber' | 'rose' | 'slate';

export const accountColors: AccountColor[] = ['sky', 'violet', 'emerald', 'amber', 'rose', 'slate'];

export type Account = {
    id: number;
    name: string;
    email: string | null;
    color: AccountColor;
    connected: boolean;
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
    all_day: boolean;
    starts_at: string;
    ends_at: string;
    time: string;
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
