use leptos::prelude::*;

#[component]
pub fn SortPeople() -> impl IntoView {
    let (by_age, set_by_age) = signal(false);
    let people = vec![
        ("Zoe".to_string(), 31u32),
        ("Amy".to_string(), 25),
        ("Max".to_string(), 40),
    ];
    let sorted = Memo::new(move |_| {
        let mut v = people.clone();
        if by_age.get() {
            v.sort_by_key(|p| p.1);
        } else {
            v.sort_by(|a, b| a.0.cmp(&b.0));
        }
        v
    });

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_by_age.update(|b| *b = !*b)>
                {move || if by_age.get() { "Sort by name" } else { "Sort by age" }}
            </button>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || sorted.get()
                     key=|p| p.0.clone()
                     children=move |(name, age)| view! { <li>{name} " (" {age} ")"</li> } />
            </ul>
        </div>
    }
}
