# run-222-qwen35-9b-prompt-v4 — component report

**Compile@1:** 5/20 (25.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 3 | 4 | 75.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 2 | 4 | 50.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C016 ProfileForm (T1; signal;form;input)
- C020 Card (T1; props)
- C047 StepForm (T3; signal;conditional;input;disabled)
- C054 EffectDeps (T3; signal;effect)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0308]: mismatched types |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error[E0599]: the method `get` exists for type `bool`, but its trait bounds were not satisfied |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error: missing type for `const` item |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0308]: mismatched types |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error: unexpected closing delimiter: `}` |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0308]: mismatched types |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0308]: mismatched types |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error: unexpected closing delimiter: `}` |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0433]: cannot find module or crate `tokio` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0423]: cannot find value `ThemeContext` in this scope |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0425]: cannot find function `setInterval` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | signal read/write | error[E0425]: cannot find function `read` in this scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error: struct literal body without path |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0599]: no method named `includes` found for struct `std::string::String` in the current scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error: expected `{`, found `}` |

## Failure categories

- signal read/write: 6
- ownership/clone/closure: 4
- effect/timer/lifecycle: 2
- view! syntax: 1
- async/resource: 1
- context: 1
