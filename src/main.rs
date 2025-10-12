#![allow(non_snake_case)]

use dioxus::{document::Stylesheet, prelude::*};
use dioxus_logger::tracing;

fn main() {
    tracing_wasm::set_as_global_default();
    launch(App);
}

fn App() -> Element {
    // let message: &str = "Hello";
    // let number: i32 = 10;
    // let is_valid = true;
    // rsx!(
    //     "
    //     message: {message},
    //     number: {number},
    //     is_valid: {is_valid},
    //     "
    // )

    // rsx!(div {
    //     background_color: "yellow",
    //     h1 { color: "red", "Hello" }
    //     h2 { color: "blue", "world" }
    //     p { font_size: "100px", "Hello world" }
    // })

    // rsx!(
    //     Stylesheet { href: asset!("assets/main.css") }
    //     div {
    //         h1 {class: "a", "Hello"}
    //     }
    // )

    /*     rsx!(
        Stylesheet { href: asset!("assets/main.css") }
        div {
            Hello{}
            Hello{}
        }
    ) */

    /* let p1 = Person {
        name: "Jim".to_string(),
        age: 20,
    };

    let p2 = Person {
        name: "Tom".to_string(),
        age: 25,
    };

    let show = false;

    rsx!(
        Stylesheet { href: asset!("assets/main.css") }
        div {
            if show {
                Hello{person: p1}
            } else {
                Hello{person: p2}
            }
        }
    ) */

    /*     let value = String::from("Hello World!");
    rsx!(
        Stylesheet { href: asset!("assets/main.css") }
        div {
            Hello { value }
        }
    ) */

    /*     let value = String::from("Hello World!");
    use_context_provider(|| Signal::new(value));
    rsx!(
        div{Hello {  }}
    ) */

    rsx!(
        Stylesheet { href: asset!("assets/main.css") }
        div { Hello {  } }
    )
}

/* #[component]
fn Hello(person: ReadOnlySignal<Person>) -> Element {
    let p = &*person.read();

    rsx!(
        h1 { "Hello {p.name.clone()}, your are {p.age.to_string()}" }
    )
} */

/* #[component]
fn Hello() -> Element {
    rsx!(button { onclick: move |_e| { tracing::info!("Hello world!") }, "click" })
} */

/* fn Hello() -> Element {
    let mut count = use_signal(|| 0);
    rsx!(
        div {
            h1 { "count: {count}" }
        }
        button {
            onclick: move |_e| count += 1,
            "+1"
        }
        button {
            onclick: move |_e| count.set(0),
            "reset"
        }
        button {
            onclick: move |_e| count -= 1,
            "-1"
        }
    )
} */

/* #[component]
fn Hello(value: String) -> Element {
    rsx!(
        div {
            World { value: value }
        }
    )
} */

/* #[component]
fn Hello() -> Element {
    rsx!(
        div {
            World {}
        }
    )
} */

/* #[component]
fn Hello() -> Element {
    use_effect(||{
        tracing::info!("hello world!")
    });

    rsx!(
        div { "Hello" }
    )
} */

#[component]
fn Hello() -> Element {
    let condition = true;

    /* rsx!(
        div {
            hidden: condition, "Hello"
        }
    ) */

    let v1 = vec!["Hello", "World", "hello", "world"];

    let mut message = use_signal(|| String::from(""));

    rsx!(
        div {class: if condition {"a"} else {"b"}, "Hello"}
        for i in 0..3 {
            div { "hello {i}" }
        }

        {
            v1.iter().map(|item| rsx!(
                h1 { "{item}" }
            ))
        }

        div {
            h1 {"message: {message}"}
            input {r#type: "text", oninput: move |e| message.set(e.value())}
        }
    )
}

#[derive(Clone, PartialEq)]
struct Person {
    name: String,
    age: i32,
}

#[component]
fn World() -> Element {
    let value = use_context::<Signal<String>>();

    rsx!(
        h1 { "{value}" }
    )
}
