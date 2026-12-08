use leptos::prelude::*;

#[component]
pub fn VolumeSlider() -> impl IntoView {
    let (volume, set_volume) = signal(50u32);

    view! {
        <div class="flex items-center gap-3">
            <span class="text-slate-500">"\u{1F507}"</span>
            <input type="range"
                   min="0"
                   max="100"
                   class="w-40"
                   prop:value=move || volume.get().to_string()
                   on:input=move |ev| set_volume.set(event_target_value(&ev).parse().unwrap_or(0)) />
            <span class="w-8 text-slate-900">{volume}</span>
        </div>
    }
}
