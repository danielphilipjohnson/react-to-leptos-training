use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let (first, set_first) = signal(String::new());
    let (last, set_last) = signal(String::new());

    let full_name = Memo::new(move || {
        let f = first.get();
        let l = last.get();
        if f.is_empty() && l.is_empty() {
            "-".to_string()
        } else {
            vec![f, l].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
        }
    });

    view! {
        <form class="flex flex-col gap-2" on:submit=move |ev| ev.prevent_default()>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="First name"
                   prop:value=move || first.get()
                   on:input=move |ev| set_first.set(event_target_value(&ev)) />
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Last name"
                   prop:value=move || last.get()
                   on:input=move |ev| set_last.set(event_target_value(&ev)) />
            <p class="text-slate-700">
                "Full name: " {move || full_name.get()}
            </p>
        </form>
    }
}
