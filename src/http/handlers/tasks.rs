use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::models::Task;

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct NewTask {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub due_on: Date,
}

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct EditTask {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    pub due_on: Sometimes<Date>,
    #[fill(skip)]
    pub completed: Sometimes<bool>,
}

pub async fn store(Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    create!(Task { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn update(mut task: Task, Valid(input): Valid<EditTask>) -> laravel::Result<Redirect> {
    update!(task { ..&input }).await?;

    if let Sometimes::Present(completed) = input.completed {
        update!(task {
            completed_at: completed.then(|| laravel::now().timestamp())
        })
        .await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    Ok(Redirect::back())
}
