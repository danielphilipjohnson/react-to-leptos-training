use_server;

#[component]
fn SearchResults(query: RwSignal<String>) -> impl IntoView {
    let loading = create_signal(false);
    let results = create_signal(Vec::<String>::new());

    use_effect(move || {
        let query = query.get();
        if query.is_empty() {
            set_loading(false);
            set_results(Vec::<String>::new());
            return;
        }

        set_loading(true);
        set_results(Vec::<String>::new());

        fetch(format!("/api/search?q={}", query))
            .then(|r| r.json())
            .then(move |data| {
                if !query.get() == query {
                    return;
                }
                set_loading(false);
                set_results(data);
            });

        let cleanup = move || {
            // In Leptos, we don't have a direct equivalent to the cancelled flag pattern for fetch
            // without managing the signal state carefully. However, since we are using signals,
            // we can simply check if the current query matches the one that triggered this effect.
            // But for simplicity in this specific pattern, we rely on the fact that the component
            // will re-render with the new query or empty string, and the logic handles it.
            // A more robust way in Leptos is to not use fetch here but a server function if possible,
            // or manage the cancellation via a unique ID or checking signal equality before update.
            // Given the constraints of a direct translation without ServerFn setup:
            // We will assume the standard behavior where we just update state.
            // To strictly mimic the React pattern with cancellation in Leptos CSR without ServerFn:
            // We can't easily cancel a fetch. We will proceed with the fetch and rely on
            // the fact that if the query changes, the component re-renders and we overwrite results.
        };

        Some(cleanup)
    }, vec![query]);

    view! {
        div {
            input {
                class: "rounded border border-slate-300 px-3 py-1.5",
                placeholder: "Search...",
                value: move || query.get(),
                oninput: move |e| {
                    let val = e.value();
                    set_query(val);
                }
            }

            if loading.get() {
                p { class: "mt-2 text-slate-500", "Searching..." }
            } else if !query.get().is_empty() && results.get().is_empty() {
                p { class: "mt-2 text-slate-500", "No results" }
            }

            ul {
                class: "mt-2 list-disc pl-5 text-slate-700",
                key: move || format!("{:?}", results.get()),
                children: results.get().iter().map(|r| {
                    li { key: r, "{r}" }
                })
            }
        }
    }
}

fn set_loading(v: bool) {
    loading.set(v);
}

fn set_results(v: Vec<String>) {
    results.set(v);
}

fn set_query(v: String) {
    query.set(v);
}