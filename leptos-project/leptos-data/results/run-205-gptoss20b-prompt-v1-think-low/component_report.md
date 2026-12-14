# run-205-gptoss20b-prompt-v1-think-low — component report

**Compile@1:** 0/20 (0.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 0 | 4 | 0.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 0 | 4 | 0.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- None

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C012 | DoubleCount | T1 | signal;memo;derived | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C016 | ProfileForm | T1 | signal;form;input | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C020 | Card | T1 | props | view! syntax | error[E0425]: cannot find type `Scope` in this scope |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error[E0425]: cannot find type `Scope` in this scope |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0425]: cannot find type `Scope` in this scope |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0425]: cannot find type `Scope` in this scope |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0425]: cannot find function `use_state` in this scope |
| C054 | EffectDeps | T3 | signal;effect | effect/timer/lifecycle | error[E0425]: cannot find type `Scope` in this scope |
| C059 | StatsBar | T3 | signal;memo;input | ownership/clone/closure | error[E0425]: cannot find type `Scope` in this scope |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0432]: unresolved import `wasm_bindgen_futures` |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0432]: unresolved import `leptos::context::ContextProvider` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0425]: cannot find type `Scope` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0425]: cannot find function `create_signal` in this scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0432]: unresolved import `serde` |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0425]: cannot find type `Scope` in this scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | format/prose/markdown | error: unknown start of token: ` |

## Failure categories

- signal read/write: 7
- ownership/clone/closure: 5
- effect/timer/lifecycle: 3
- view! syntax: 2
- async/resource: 1
- context: 1
- format/prose/markdown: 1
