```rust
use leptos::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let (first, set_first) = create_signal(String::new());
    let (last, set_last) = create_signal(String::new());

    let full_name = move || {
        let f = first.get();
        let l = last.get();
        let parts: Vec<&str> = [f.as_str(), l.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
        if parts.is_empty() {
            "—".to_string()
        } else {
            parts.join(" ")
        }
    };

    view! {
        <form
            class="flex flex-col gap-2"
            onsubmit=|ev| {
                ev.prevent_default();
            }
        >
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                prop:value=first
                on:input=move |ev| {
                    set_first.set(event_target_value(&ev));
                }
            />
            <input
                class="rounded border border-slate-300 px-3 py.1.5"
                placeholder="Last name"
                prop:value=last
                on:input=move |ev| {
                    set_last.set(event_target_value(&ev));
                }
            />
            <p class="text-slate-700">
                "Full name: " {move || full_name()}
            </p>
        </form>
    }
}

fn event_target_value(ev: leptos::ev::WindowEvent) -> String {
    // Helper to extract value from input in Leptos
    use web_sys::HtmlInputElement;
    let target = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
    target.value()
}
```