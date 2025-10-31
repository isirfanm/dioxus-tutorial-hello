#![allow(non_snake_case)]

use dioxus::{document::Stylesheet, prelude::*};
use dioxus_logger::tracing::info;
use futures_util::StreamExt;
// use dioxus_logger::tracing;
use serde::Deserialize;

#[derive(Routable, PartialEq, Clone)]
enum Route {
    #[route("/")]
    #[redirect("/a", || Route::Hello {  })]
    Hello {},
    #[route("/world/:id")]
    World { id: i32 },
    #[route("/:..a")]
    NotFound { a: Vec<String> },
}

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

    /* rsx!(
        Stylesheet { href: asset!("assets/main.css") }
        div { Hello {  } }
    ) */

    let main_css = asset!("assets/main.css");
    rsx!(
        Stylesheet { href: main_css }

        Router::<Route> {}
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

enum Action {
    Start,
    Stop,
}

#[derive(Deserialize)]
struct ImageResponse {
    message: String,
    status: String,
}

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
    let navigator = use_navigator();
    let cb = use_callback(move |e: Event<FormData>| message.set(e.value()));

    let dog_img = asset!("assets/dog.jpg");

    let mut img_resource = use_resource(|| async {
        reqwest::get("https://dog.ceo/api/breeds/image/random")
            .await
            .unwrap()
            .json::<ImageResponse>()
            .await
            .unwrap()
    });

    let image_url = match &*img_resource.read_unchecked() {
        Some(res) => res.message.clone(),
        None => String::new(),
    };

    let mut count = use_signal(|| 0);
    let memo = use_memo(move || count * 2);
    let client = use_coroutine(|mut rx: UnboundedReceiver<Action>| async move {
        while let Some(msg) = rx.next().await {
            match msg {
                Action::Start => info!("start"),
                Action::Stop => info!("stop"),
            }
        }
    });

    rsx!(
        /* div {class: if condition {"a"} else {"b"}, "Hello"}
        for i in 0..3 {
            div { "hello {i}" }
        }

        {
            v1.iter().map(|item| rsx!(
                h1 { "{item}" }
            ))
        } */

        /* div {
            h1 {"message: {message}"}
            input {r#type: "text", oninput: move |e| message.set(e.value())}
            Link {to: Route::World { id: 1 }, "World"}
            button { onclick: move |_| {
                match navigator.push(Route::World { id: 1 }) {
                    None => (),
                    Some(f) => println!("{:?}", f),
                }
            }, "Go to The World" }
        } */

        div {
            h1 {"message : {message}"}
            input {r#type: "text", oninput: move |e| cb(e)}
            Link {to: Route::World{id: 1}, "World"}
            button {
                onclick: move |_| {
                    match navigator.push(Route::World { id: 1 }) {
                        None => (),
                        Some(f) => println!("{:?}", f),
                    }
                }, "Go to The World"
            }
            img { src: "{dog_img}", width: "200px", height: "200px" }
            if !image_url.is_empty() {
                h1 { "url: {image_url}"}
                img { src: image_url, width: "200px", height: "200px" }
            }
            button { onclick: move |_| img_resource.restart(), "Get another picture" }

            button { onclick: move |_| count+= 1, "+1" }
            h2 { "count: {count}"}
            h2 { "memo: {memo}" }

            div {
                h1 { "Hello "}
                button { onclick: move |_| client.send(Action::Start), "Start" }
                button { onclick: move |_| client.send(Action::Stop), "Stop"}
            }

        }
    )
}

#[derive(Clone, PartialEq)]
struct Person {
    name: String,
    age: i32,
}

/* #[component]
fn World() -> Element {
    let value = use_context::<Signal<String>>();

    rsx!(
        h1 { "{value}" }
    )
} */

#[component]
fn World(id: i32) -> Element {
    let navigator = use_navigator();
    let cb = use_callback(move |_| navigator.go_back());

    rsx!(
        h1 { "World id : {id}" }
        Link {to: Route::Hello{}, "Hello"}
        button {
            /* onclick: move |_| {
                navigator.go_back()
            }, */
            onclick: cb,
            "Go back"
        }
    )
}

#[component]
fn NotFound(a: Vec<String>) -> Element {
    rsx!(
        h1 { "Not Found" }
        for i in a {
            p { "{i}" }
        }
    )
}
