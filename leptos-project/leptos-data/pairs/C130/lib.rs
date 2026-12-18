use leptos::prelude::*;

#[component]
pub fn LifecycleChild(
    on_mount: Callback<()>,
    on_unmount: Callback<()>,
) -> impl IntoView {
    on_mount.run(());
    on_cleanup(move || on_unmount.run(()));
    view! { <p class="text-slate-700">"Child is visible"</p> }
}

#[component]
pub fn LifecycleLogger() -> impl IntoView {
    let (logs, set_logs) = signal(Vec::<String>::new());
    let (show_child, set_show_child) = signal(false);
    let (counter, set_counter) = signal(0u32);

    let add_log = move |msg: &str| {
        let n = counter.get();
        set_counter.update(|c| *c += 1);
        set_logs.update(|l| l.push(format!("[{}] {}", n, msg)));
    };

    add_log("mounted");

    let handle_mount = Callback::new(move |_: ()| add_log("child mounted"));
    let handle_unmount = Callback::new(move |_: ()| add_log("child unmounted"));

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_show_child.update(|s| *s = !*s)>
                {move || if show_child.get() { "Hide child" } else { "Show child" }}
            </button>
            <Show when=move || show_child.get()>
                <LifecycleChild on_mount=handle_mount on_unmount=handle_unmount />
            </Show>
            <ul class="mt-2 list-disc pl-5 text-sm text-slate-500">
                <For each=move || logs.get()
                     key=|log| log.clone()
                     children=move |log| view! { <li>{log}</li> } />
            </ul>
            <Show when=move || !logs.get().is_empty()>
                <button class="mt-2 rounded bg-slate-200 px-3 py-1.5 text-sm"
                        on:click=move |_| set_logs.set(Vec::new())>
                    "Clear log"
                </button>
            </Show>
        </div>
    }
}
