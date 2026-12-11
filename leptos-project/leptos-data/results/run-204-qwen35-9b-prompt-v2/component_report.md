# run-204-qwen35-9b-prompt-v2 — component report

**Compile@1:** 1/20 (5.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 1 | 4 | 25.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 0 | 4 | 0.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C020 Card (T1; props)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C012 | DoubleCount | T1 | signal;memo;derived | signal read/write | error[E0308]: mismatched types |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0599]: no method named `call` found for struct `leptos::prelude::Callback<In, Out>` in the current scope |
| C016 | ProfileForm | T1 | signal;form;input | signal read/write | error[E0599]: no method named `value` found for struct `Event` in the current scope |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error[E0599]: no method named `child` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |
| C037 | NavBar | T2 | signal;list;class | signal read/write | error: missing type for `const` item |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `HtmlElement<Textarea, (Class<&str>, _), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error[E0277]: can't compare `&std::string::String` with `std::string::String` |
| C042 | SortToggle | T2 | signal;memo | signal read/write | error[E0308]: mismatched types |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0614]: type `{integer}` cannot be dereferenced |
| C049 | EditableList | T3 | signal;list;conditional;input | signal read/write | error: expected type, found `{` |
| C054 | EffectDeps | T3 | signal;effect | effect/timer/lifecycle | error[E0599]: the method `get` exists for tuple `(ReadSignal<{integer}>, WriteSignal<{integer}>)`, but its trait bounds were not satisfied |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error: expected one of `.`, `;`, `?`, `}`, or an operator, found `=>` |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error: Self-closing elements like <input> cannot have children. |
| C072 | ThemeProvider | T4 | context;props;signal | context | error: expected `{`, found `(` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0308]: mismatched types |
| C085 | FilterSortCount | T4 | signal;memo;list;input | signal read/write | error: missing `in` in `for` loop |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error: struct literal body without path |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0609]: no field `value` on type `Event` |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error[E0425]: cannot find function `readable_signal` in this scope |

## Failure categories

- signal read/write: 12
- effect/timer/lifecycle: 3
- view! syntax: 1
- ownership/clone/closure: 1
- async/resource: 1
- context: 1
