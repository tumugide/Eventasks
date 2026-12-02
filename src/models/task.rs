use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub due_on: Date,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            title: fake.sentence(),
            due_on: laravel::time::today(),
        })
    }

    pub fn due_on(self, date: Date) -> Self {
        self.state(move |task, _| task.due_on(date))
    }

    pub fn completed(self) -> Self {
        self.state(|task, _| task.completed_at(laravel::now()))
    }
}
