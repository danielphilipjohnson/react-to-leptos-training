```rust
use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);
    let tags = vec!["react".to_string(), "rust".to_string(), "wasm".to_string(), "signals".to_string()];

    view! {
        <div class="flex flex-wrap gap-2">
            {tags.iter().map(|t| {
                let t_clone = t.clone();
                view! { 
                    <button 
                        key=t_clone 
                        class=move || if selected.get().contains(&t_clone) {
                            "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                        } else {
                            "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                        }
                        on:click=move |_| {
                            let mut s = selected.get().clone();
                            if s.contains(&t_clone) {
                                s.retain(|x| x != &t_clone);
                            } else {
                                s.push(t_clone.clone());
                            }
                            set_selected.set(s);
                        }
                    >{t_clone}</button> 
                }
            }).collect()}
        </div>
    }
}
```