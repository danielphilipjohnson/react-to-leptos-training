use leptos::prelude::*;

static NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal::<Vec<Todo>>(vec![]);
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);

    let add = move || {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        set_todos.update(|ts| {
            ts.push(Todo { id, text: t.clone(), done: false });
        });
        set_text.set(String::new());
    };

    let visible = todos
        .get()
        .iter()
        .filter(|t| match filter.get() {
            Filter::All => true,
            Filter::Done => t.done,
            Filter::Active => !t.done,
        })
        .cloned()
        .collect::<Vec<_>>();

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    value=text
                    on:input=move |ev| {
                        let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                        set_text.set(input.value());
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| add()
                >
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {Filter::ALL_VARIANTS.iter().map(|f| {
                    let f = *f;
                    view! {
                        <button
                            key=f
                            class=move || {
                                if filter.get() == f {
                                    "font-semibold text-slate-900 underline"
                                } else {
                                    "text-slate-500"
                                }
                            }
                            on:click=move |_| set_filter.set(f)
                        >
                            {f.to_string()}
                        </button>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <ul class="mt-2 list-disc pl-5">
                {visible.iter().map(|t| {
                    let t = t.clone();
                    view! {
                        <li key=t.id>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked=t.done
                                    on:change=move |_| {
                                        set_todos.update(|ts| {
                                            for x in ts.iter_mut() {
                                                if x.id == t.id {
                                                    x.done = !