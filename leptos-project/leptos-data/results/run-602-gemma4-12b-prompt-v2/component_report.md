# run-602-gemma4-12b-prompt-v2 — component report

**Compile@1:** 5/20 (25.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 2 | 4 | 50.0 |
| T2 | 1 | 5 | 20.0 |
| T3 | 1 | 4 | 25.0 |
| T4 | 1 | 4 | 25.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C020 Card (T1; props)
- C042 SortToggle (T2; signal;memo)
- C054 EffectDeps (T3; signal;effect)
- C078 IntervalTimer (T4; signal;effect;timer)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | ownership/clone/closure | error[E0106]: missing lifetime specifier |
| C016 | ProfileForm | T1 | signal;form;input | format/prose/markdown | error: unknown start of token: ` |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error: wrong close tag found |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error: missing type for `const` item |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0425]: cannot find type `HtmlTextAreaElement` in module `leptos::html` |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error: missing type for `const` item |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0277]: the trait bound `Input: JsCast` is not satisfied |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error: open tag has no corresponding close tag |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0599]: no method named `parse` found for struct `leptos::prelude::ReadSignal<std::string::String>` in the current scope |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0432]: unresolved import `wasm_bindgen` |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0562]: `impl Trait` is not allowed in field types |
| C085 | FilterSortCount | T4 | signal;memo;list;input | signal read/write | error[E0277]: the trait bound `Input: JsCast` is not satisfied |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0433]: cannot find module or crate `reqwest` in this scope |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0432]: unresolved import `wasm_bindgen` |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0599]: no method named `key` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |

## Failure categories

- signal read/write: 6
- ownership/clone/closure: 4
- format/prose/markdown: 1
- view! syntax: 1
- async/resource: 1
- context: 1
- effect/timer/lifecycle: 1
