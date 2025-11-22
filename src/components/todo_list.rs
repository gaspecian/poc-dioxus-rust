use dioxus::prelude::*;
use crate::models::{Todo, CreateTodo, UpdateTodo};
use crate::services::TodoService;
use crate::components::{TodoItem, TodoForm};

#[component]
pub fn TodoList(service: TodoService) -> Element {
    let todos = use_signal(Vec::<Todo>::new);
    let loading = use_signal(|| false);

    // Load todos on component mount
    use_effect({
        let service = service.clone();
        move || {
            spawn({
                let service = service.clone();
                let mut todos = todos.clone();
                let mut loading = loading.clone();
                async move {
                    loading.set(true);
                    match service.get_all().await {
                        Ok(todo_list) => todos.set(todo_list),
                        Err(_) => {} // Handle error silently for now
                    }
                    loading.set(false);
                }
            });
        }
    });

    rsx! {
        div {
            class: "todo-app",
            h1 { "Todo App" }
            TodoForm { 
                on_submit: {
                    let service = service.clone();
                    let todos = todos.clone();
                    move |new_todo: CreateTodo| {
                        let service = service.clone();
                        let mut todos = todos.clone();
                        spawn(async move {
                            if let Ok(todo) = service.create(new_todo).await {
                                todos.with_mut(|list| list.insert(0, todo));
                            }
                        });
                    }
                }
            }
            if loading() {
                div { class: "loading", "Loading..." }
            } else {
                div {
                    class: "todo-list",
                    for todo in todos.read().iter() {
                        TodoItem {
                            key: "{todo.id}",
                            todo: todo.clone(),
                            on_toggle: {
                                let service = service.clone();
                                let todos = todos.clone();
                                let todo_id = todo.id;
                                move |_: uuid::Uuid| {
                                    let service = service.clone();
                                    let mut todos = todos.clone();
                                    spawn(async move {
                                        let current_completed = todos.read().iter()
                                            .find(|t| t.id == todo_id)
                                            .map(|t| t.completed)
                                            .unwrap_or(false);
                                        let update = UpdateTodo {
                                            title: None,
                                            description: None,
                                            completed: Some(!current_completed),
                                        };
                                        if let Ok(Some(updated_todo)) = service.update(todo_id, update).await {
                                            todos.with_mut(|list| {
                                                if let Some(pos) = list.iter().position(|t| t.id == todo_id) {
                                                    list[pos] = updated_todo;
                                                }
                                            });
                                        }
                                    });
                                }
                            },
                            on_delete: {
                                let service = service.clone();
                                let todos = todos.clone();
                                let todo_id = todo.id;
                                move |_: uuid::Uuid| {
                                    let service = service.clone();
                                    let mut todos = todos.clone();
                                    spawn(async move {
                                        if service.delete(todo_id).await.unwrap_or(false) {
                                            todos.with_mut(|list| list.retain(|t| t.id != todo_id));
                                        }
                                    });
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}
