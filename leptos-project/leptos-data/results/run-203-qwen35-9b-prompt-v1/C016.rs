use_signal!;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let first = use_signal(|| String::new());
    let last = use_signal(|| String::new());

    let full_name = move || {
        [first(), last()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };

    view! {
        <form class="flex flex-col gap-2" onsubmit=move |_| event::prevent_default()>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                value=first
                oninput=move |e| {
                    let target = e.target();
                    first.set(target.value());
                }
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                value=last
                oninput=move |e| {
                    let target = e.target();
                    last.set(target.value());
                }
            />
            <p class="text-slate-700">Full name: {full_name() || "—"} </p>
        </form>
    }
}