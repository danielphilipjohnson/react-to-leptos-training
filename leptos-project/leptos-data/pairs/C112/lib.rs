use leptos::prelude::*;

#[component]
pub fn OnboardingWizard() -> impl IntoView {
    let (step, set_step) = signal(0usize);
    let (done, set_done) = signal(false);

    let steps = ["Welcome", "Features", "Get Started"];
    let total = steps.len();

    let progress = Memo::new(move |_| {
        ((step.get() + 1) as f64 / total as f64) * 100.0
    });
    let show_back = Memo::new(move |_| step.get() > 0);
    let show_next = Memo::new(move |_| step.get() < total - 1);
    let show_finish = Memo::new(move |_| step.get() >= total - 1);

    view! {
        <div>
            <Show when=move || done.get()>
                <div>
                    <h1 class="text-xl font-bold text-slate-900">"Welcome aboard!"</h1>
                    <p class="mt-2 text-slate-700">"Your account is ready to go."</p>
                </div>
            </Show>
            <Show when=move || !done.get()>
                <div>
                    <div class="mb-2 h-2 w-full rounded bg-slate-200">
                        <div class="h-2 rounded bg-slate-900 transition-all"
                             style:width=move || format!("{}%", progress.get()) />
                    </div>
                    <p class="text-sm text-slate-500">
                        "Step " {move || step.get() + 1} " of " {total}
                    </p>

                    <div class="mt-4">
                        <Show when=move || step.get() == 0>
                            <div>
                                <h2 class="text-lg font-semibold text-slate-700">"Welcome"</h2>
                                <p class="text-slate-700">"Thanks for joining us!"</p>
                            </div>
                        </Show>
                        <Show when=move || step.get() == 1>
                            <div>
                                <h2 class="text-lg font-semibold text-slate-700">"Features"</h2>
                                <p class="text-slate-700">"Here is what you can do."</p>
                            </div>
                        </Show>
                        <Show when=move || step.get() == 2>
                            <div>
                                <h2 class="text-lg font-semibold text-slate-700">"Get Started"</h2>
                                <p class="text-slate-700">"You are all set."</p>
                            </div>
                        </Show>
                    </div>

                    <div class="mt-4 flex items-center gap-2">
                        <Show when=move || show_back.get()>
                            <button class="rounded bg-slate-200 px-3 py-1.5"
                                    on:click=move |_| set_step.update(|s| *s -= 1)>
                                "Back"
                            </button>
                        </Show>
                        <Show when=move || show_next.get()>
                            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                                    on:click=move |_| set_step.update(|s| *s += 1)>
                                "Next"
                            </button>
                        </Show>
                        <Show when=move || show_finish.get()>
                            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                                    on:click=move |_| set_done.set(true)>
                                "Finish"
                            </button>
                        </Show>
                        <button class="ml-auto text-sm text-slate-500 underline"
                                on:click=move |_| set_done.set(true)>
                            "Skip"
                        </button>
                    </div>
                </div>
            </Show>
        </div>
    }
}
