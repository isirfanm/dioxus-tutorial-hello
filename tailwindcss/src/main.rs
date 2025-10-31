#![allow(non_snake_case)]

use dioxus::prelude::*;

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    rsx!(
        h1 { "Hello world!" }
    )
}
