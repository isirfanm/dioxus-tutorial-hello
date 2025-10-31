#![allow(non_snake_case)]

use dioxus::prelude::*;

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    rsx!(
        h1 { class: "text-sky-500 bg-slate-500 text-5xl", "Hello world!" }
    )
}
