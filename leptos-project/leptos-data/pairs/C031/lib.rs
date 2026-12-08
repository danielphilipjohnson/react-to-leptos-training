use leptos::prelude::*;

#[component]
pub fn Calc() -> impl IntoView {
    let (a, set_a) = signal("2".to_string());
    let (b, set_b) = signal("3".to_string());
    let (op, set_op) = signal("+".to_string());
    let result = Memo::new(move |_| {
        let x: f64 = a.get().parse().unwrap_or(0.0);
        let y: f64 = b.get().parse().unwrap_or(0.0);
        match op.get().as_str() {
            "+" => x + y,
            "-" => x - y,
            "*" => x * y,
            "/" => if y != 0.0 { x / y } else { f64::NAN },
            _ => f64::NAN,
        }
    });

    view! {
        <div class="flex items-center gap-2">
            <input type="number"
                   class="w-20 rounded border border-slate-300 px-2 py-1.5"
                   prop:value=move || a.get()
                   on:input=move |ev| set_a.set(event_target_value(&ev)) />
            <select class="rounded border border-slate-300 px-2 py-1.5"
                    prop:value=move || op.get()
                    on:change=move |ev| set_op.set(event_target_value(&ev))>
                <option value="+">"+"</option>
                <option value="-">"-"</option>
                <option value="*">"*"</option>
                <option value="/">"/"</option>
            </select>
            <input type="number"
                   class="w-20 rounded border border-slate-300 px-2 py-1.5"
                   prop:value=move || b.get()
                   on:input=move |ev| set_b.set(event_target_value(&ev)) />
            <span class="font-semibold text-slate-900">"= " {result}</span>
        </div>
    }
}
