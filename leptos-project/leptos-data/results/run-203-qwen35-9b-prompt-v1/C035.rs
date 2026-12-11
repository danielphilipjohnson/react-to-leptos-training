import { Signal } from "preact/signals-core";
import { component$ } from "@leptosjs/leptos";

#[component]
fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    view! {
        if formal {
            <h1 class="text-xl font-semibold text-slate-900">
                "Good day, "
                {name}
                "."
            </h1>
        } else {
            <p class="text-slate-700">
                "Hey "
                {name}
                "!"
            </p>
        }
    }
}