use:: {
    create_signal,
    create_memo,
    create_effect,
    show_if_some,
    view,
    input,
    button,
    div,
    p,
};

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = create_signal(vec![2, 4]);
    let (text, set_text) = create_signal(String::new());

    let add = move || {
        if let Ok(n) = text().parse::<i32>() {
            let mut new_nums = nums().clone();
            new_nums.push(n);
            set_nums(new_nums);
            set_text(String::new());
        }
    };

    let sum = create_memo(move |_| nums().iter().sum::<i32>());

    view! {
        div {
            input {
                class: "w-24 rounded border border-slate-300 px-3 py-1.5",
                placeholder: "number",
                value: text,
                oninput: move |e| set_text(e.value())
            }
            button {
                class: "ml-2 rounded bg-slate-900 px-3 py-1.5 text-white",
                onclick: move |_| add(),
                "Add"
            }
            p {
                class: "mt-2 text-slate-700",
                format!(
                    "n={} sum={} avg={}",
                    nums().len(),
                    sum(),
                    if let Some(avg) = nums().len() as f32 / nums().len() as f32 {
                        format!("{:.1}", avg)
                    } else {
                        String::from("0")
                    }
                )
            }
        }
    }
}