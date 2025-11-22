use dioxus::prelude::*;
use crate::models::CreateTodo;

#[component]
pub fn TodoForm(on_submit: EventHandler<CreateTodo>) -> Element {
    let mut title = use_signal(|| String::new());
    let mut description = use_signal(|| String::new());

    let submit = move |_| {
        let title_val = title.read().clone();
        if !title_val.trim().is_empty() {
            let desc = description.read().clone();
            let new_todo = CreateTodo {
                title: title_val,
                description: if desc.trim().is_empty() { None } else { Some(desc) },
            };
            on_submit.call(new_todo);
            title.set(String::new());
            description.set(String::new());
        }
    };

    rsx! {
        form {
            class: "todo-form",
            onsubmit: submit,
            input {
                class: "todo-input",
                r#type: "text",
                placeholder: "Add a new todo...",
                value: "{title}",
                oninput: move |e| title.set(e.value()),
            }
            textarea {
                class: "todo-textarea",
                placeholder: "Description (optional)",
                value: "{description}",
                oninput: move |e| description.set(e.value()),
            }
            button {
                class: "submit-btn",
                r#type: "submit",
                "Add Todo"
            }
        }
    }
}
