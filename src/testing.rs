use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
            // Keep real integration credentials from `.env` out of tests...
            ("CALENDAR_TIMEZONE", "UTC"),
            ("LINEAR_API_KEY", ""),
            ("LINEAR_TEAM_ID", ""),
            ("JIRA_BASE_URL", ""),
            ("JIRA_EMAIL", ""),
            ("JIRA_API_TOKEN", ""),
            ("JIRA_PROJECT_KEY", ""),
            ("GOOGLE_CLIENT_ID", ""),
            ("GOOGLE_CLIENT_SECRET", ""),
            ("MICROSOFT_CLIENT_ID", ""),
            ("MICROSOFT_CLIENT_SECRET", ""),
        ])
        .refresh_database()
}
