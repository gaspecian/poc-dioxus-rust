use dioxus::prelude::*;
use crate::models::Todo;

#[component]
pub fn TodoItem(
    todo: Todo,
    on_toggle: EventHandler<uuid::Uuid>,
    on_delete: EventHandler<uuid::Uuid>,
) -> Element {
    rsx! {
        div {
            class: "todo-item",
            div {
                class: "todo-content",
                input {
                    r#type: "checkbox",
                    checked: todo.completed,
                    onchange: move |_| on_toggle.call(todo.id),
                }
                div {
                    class: if todo.completed { "todo-text completed" } else { "todo-text" },
                    h3 { "{todo.title}" }
                    if let Some(desc) = &todo.description {
                        p { "{desc}" }
                    }
                }
            }
            button {
                class: "delete-btn",
                onclick: move |_| on_delete.call(todo.id),
                "Delete"
            }
        }
    }
}
