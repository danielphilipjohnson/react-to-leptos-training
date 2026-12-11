# run-205-qwen35-9b-prompt-v3 — component report

**Compile@1:** 4/20 (20.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 3 | 4 | 75.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 1 | 4 | 25.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C016 ProfileForm (T1; signal;form;input)
- C020 Card (T1; props)
- C054 EffectDeps (T3; signal;effect)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0308]: mismatched types |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error[E0599]: the method `get` exists for type `bool`, but its trait bounds were not satisfied |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error: unexpected closing delimiter: `}` |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0425]: cannot find function `target_value` in this scope |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error: unexpected closing delimiter: `}` |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0308]: mismatched types |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0425]: cannot find function `target_value` in this scope |
| C049 | EditableList | T3 | signal;list;conditional;input | signal read/write | error[E0308]: mismatched types |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0425]: cannot find function `target_value` in this scope |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0425]: cannot find value `set_query` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0423]: cannot find value `ThemeContext` in this scope |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0425]: cannot find function `setInterval` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0599]: no method named `value` found for struct `Event` in the current scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error: struct literal body without path |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error: unexpected closing delimiter: `}` |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error[E0425]: cannot find type `Todo` in this scope |

## Failure categories

- signal read/write: 7
- ownership/clone/closure: 4
- effect/timer/lifecycle: 2
- view! syntax: 1
- async/resource: 1
- context: 1
