use leptos::prelude::*;

#[component]
pub fn DerivedState() -> impl IntoView {
    let (numbers, set_numbers) = signal(Vec::<i32>::new());
    let (input, set_input) = signal(String::new());

    let sum = Memo::new(move |_| numbers.get().iter().sum::<i32>());
    let avg = Memo::new(move |_| {
        let nums = numbers.get();
        if nums.is_empty() {
            0.0
        } else {
            nums.iter().sum::<i32>() as f64 / nums.len() as f64
        }
    });
    let min = Memo::new(move |_| numbers.get().iter().min().copied().unwrap_or(0));
    let max = Memo::new(move |_| numbers.get().iter().max().copied().unwrap_or(0));
    let is_empty = Memo::new(move |_| numbers.get().is_empty());

    let add = move || {
        let val = input.get();
        if let Ok(n) = val.trim().parse::<i32>() {
            set_numbers.update(|v| v.push(n));
            set_input.set(String::new());
        }
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input type="number"
                       class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Add number"
                       prop:value=move || input.get()
                       on:input=move |ev| set_input.set(event_target_value(&ev))
                       on:keydown=move |ev| {
                           if ev.key() == "Enter" { add(); }
                       } />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| add()>
                    "Add"
                </button>
                <Show when=move || !is_empty.get()>
                    <button class="rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_numbers.update(|v| { v.pop(); })>
                        "Remove last"
                    </button>
                </Show>
            </div>
            <Show when=move || is_empty.get()
                  fallback=move || view! {
                      <div>
                          <div class="mt-2 flex gap-1">
                              <For each=move || numbers.get()
                                   key=|n| *n
                                   children=move |n| view! {
                                       <span class="rounded bg-slate-200 px-2 py-1 text-sm">{n}</span>
                                   } />
                          </div>
                          <div class="mt-2 text-slate-700">
                              <p>"Sum: " {sum}</p>
                              <p>"Average: " {move || format!("{:.2}", avg.get())}</p>
                              <p>"Min: " {min}</p>
                              <p>"Max: " {max}</p>
                          </div>
                      </div>
                  }>
                <p class="mt-2 text-slate-500">"No numbers yet"</p>
            </Show>
        </div>
    }
}
