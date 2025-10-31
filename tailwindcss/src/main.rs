#![allow(non_snake_case)]

use dioxus::{document::Stylesheet, prelude::*};

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    rsx!(
        Stylesheet { href: asset!("assets/tailwind.css") }
        h1 { class: "text-sky-500 bg-slate-500 text-5xl", "Hello world!" }
    )
}
