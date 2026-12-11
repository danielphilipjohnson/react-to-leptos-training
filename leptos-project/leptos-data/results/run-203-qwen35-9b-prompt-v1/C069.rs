use_resource! {{
    let query = create_signal("leptos".to_string());
    let results = create_signal::<Option<Vec<String>>>(None);

    use_effect(move || {
        let query = query.get();
        let url = format!("/api/search?q={}", query);
        
        fetch(url)
            .then(|response| response.json())
            .then(|data| {
                results.set(Some(data));
            })
            .unwrap_or_else(|_| {
                // Handle error gracefully if needed, e.g., logging or setting an error state
                results.set(None); 
            });

        || ()
    }, [query]);

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                on:change=move |e| {
                    let value = e.detail.target.value;
                    query.set(value);
                }
                value=query()
            />
            
            <div class="mt-2">
                match results() {
                    Some(results) => {
                        view! {
                            <ul class="list-disc pl-5 text-slate-700">
                                {results.iter().map(|r| {
                                    move |r| {
                                        view! {
                                            <li>{ r }</li>
                                        }
                                    }
                                })}
                            </ul>
                        }
                    },
                    None => {
                        view! {
                            <p class="text-slate-500">"Loading..."</p>
                        }
                    }
                }
            </div>
        </div>
    }
}