use dioxus::prelude::*;

mod models;
mod components;

use models::{Todo, CreateTodo};
use components::{TodoItem, TodoForm};

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    let mut todos = use_signal(Vec::<Todo>::new);
    let mut loading = use_signal(|| false);

    // Mock data for demonstration
    use_effect(move || {
        spawn(async move {
            loading.set(true);
            // Simulate API call delay
            gloo_timers::future::TimeoutFuture::new(1000).await;
            
            // Add some mock todos
            let mock_todos = vec![
                Todo {
                    id: uuid::Uuid::new_v4(),
                    title: "Learn Dioxus".to_string(),
                    description: Some("Build a TODO app with Rust and Dioxus".to_string()),
                    completed: false,
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                },
                Todo {
                    id: uuid::Uuid::new_v4(),
                    title: "Setup PostgreSQL".to_string(),
                    description: Some("Configure database for the app".to_string()),
                    completed: true,
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                },
            ];
            
            todos.set(mock_todos);
            loading.set(false);
        });
    });

    let add_todo = move |new_todo: CreateTodo| {
        let todo = Todo {
            id: uuid::Uuid::new_v4(),
            title: new_todo.title,
            description: new_todo.description,
            completed: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        todos.with_mut(|list| list.insert(0, todo));
    };

    let toggle_todo = move |id: uuid::Uuid| {
        todos.with_mut(|list| {
            if let Some(todo) = list.iter_mut().find(|t| t.id == id) {
                todo.completed = !todo.completed;
                todo.updated_at = chrono::Utc::now();
            }
        });
    };

    let delete_todo = move |id: uuid::Uuid| {
        todos.with_mut(|list| list.retain(|t| t.id != id));
    };

    rsx! {
        style { {include_str!("../assets/style.css")} }
        div {
            id: "app",
            div {
                class: "todo-app",
                h1 { "Todo App" }
                TodoForm { on_submit: add_todo }
                if loading() {
                    div { class: "loading", "Loading..." }
                } else {
                    div {
                        class: "todo-list",
                        for todo in todos.read().iter() {
                            TodoItem {
                                key: "{todo.id}",
                                todo: todo.clone(),
                                on_toggle: toggle_todo,
                                on_delete: delete_todo,
                            }
                        }
                    }
                }
            }
        }
    }
}
