use leptos::prelude::*;

#[component]
fn Column(
    col: usize,
    board: ReadSignal<Vec<Vec<(u32, String)>>>,
    set_board: WriteSignal<Vec<Vec<(u32, String)>>>,
) -> impl IntoView {
    let titles = ["Todo", "Doing", "Done"];
    let cards = Memo::new(move |_| board.get().get(col).cloned().unwrap_or_default());
    let count = Memo::new(move |_| cards.get().len());

    view! {
        <div class="flex-1 rounded border border-slate-300 p-2">
            <h3 class="font-semibold text-slate-700">{titles[col]} " (" {count} ")"</h3>
            <ul class="mt-2 list-none pl-0">
                <For each=move || cards.get()
                     key=|(id, _)| *id
                     children=move |(id, text)| {
                         view! {
                             <li class="mb-1 rounded bg-slate-100 p-2">
                                 <p class="text-sm text-slate-700">{text}</p>
                                 <div class="mt-1 flex gap-1">
                                     <button class="rounded bg-slate-200 px-2 text-xs"
                                             disabled=move || col == 0
                                             on:click=move |_| {
                                                 set_board.update(|b| {
                                                     if col > 0 {
                                                         if let Some(pos) = b[col].iter().position(|(cid, _)| *cid == id) {
                                                             let card = b[col].remove(pos);
                                                             b[col - 1].push(card);
                                                         }
                                                     }
                                                 });
                                             }>
                                         "←"
                                     </button>
                                     <button class="rounded bg-slate-200 px-2 text-xs"
                                             disabled=move || col == 2
                                             on:click=move |_| {
                                                 set_board.update(|b| {
                                                     if col < 2 {
                                                         if let Some(pos) = b[col].iter().position(|(cid, _)| *cid == id) {
                                                             let card = b[col].remove(pos);
                                                             b[col + 1].push(card);
                                                         }
                                                     }
                                                 });
                                             }>
                                         "→"
                                     </button>
                                 </div>
                             </li>
                         }
                     } />
            </ul>
        </div>
    }
}

#[component]
pub fn KanbanBoard() -> impl IntoView {
    let (board, set_board) = signal(vec![
        vec![(0u32, "Design".to_string()), (1u32, "Build".to_string())],
        vec![(2u32, "Test".to_string())],
        vec![],
    ]);

    view! {
        <div class="flex gap-3">
            <Column col=0 board=board set_board=set_board />
            <Column col=1 board=board set_board=set_board />
            <Column col=2 board=board set_board=set_board />
        </div>
    }
}
