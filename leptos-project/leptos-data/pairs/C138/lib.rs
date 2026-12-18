use leptos::prelude::*;

#[derive(Clone, Copy)]
struct TabsCtx {
    active: ReadSignal<usize>,
    set_active: WriteSignal<usize>,
}

#[component]
fn Tab(index: usize, label: &'static str) -> impl IntoView {
    let ctx = use_context::<TabsCtx>().expect("Tabs context");

    view! {
        <button class=move || if ctx.active.get() == index {
            "border-b-2 border-slate-900 px-3 py-2 font-semibold"
        } else {
            "px-3 py-2 text-slate-500"
        }
        on:click=move |_| ctx.set_active.set(index)>
            {label}
        </button>
    }
}

#[component]
fn Panel(index: usize, children: Children) -> impl IntoView {
    let ctx = use_context::<TabsCtx>().expect("Tabs context");
    let content = children();

    view! {
        <div class=move || if ctx.active.get() == index {
            "mt-2 text-slate-700"
        } else {
            "mt-2 hidden text-slate-700"
        }>
            {content}
        </div>
    }
}

#[component]
pub fn CompoundTabs() -> impl IntoView {
    let (active, set_active) = signal(0usize);
    provide_context(TabsCtx { active, set_active });

    view! {
        <div>
            <div class="flex gap-2 border-b border-slate-300">
                <Tab index=0 label="One" />
                <Tab index=1 label="Two" />
                <Tab index=2 label="Three" />
            </div>
            <Panel index=0>"First panel"</Panel>
            <Panel index=1>"Second panel"</Panel>
            <Panel index=2>"Third panel"</Panel>
        </div>
    }
}
