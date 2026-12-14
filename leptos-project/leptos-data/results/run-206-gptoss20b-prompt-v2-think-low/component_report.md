# run-206-gptoss20b-prompt-v2-think-low — component report

**Compile@1:** 3/20 (15.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 2 | 4 | 50.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 1 | 4 | 25.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C020 Card (T1; props)
- C054 EffectDeps (T3; signal;effect)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0599]: no method named `call` found for struct `leptos::prelude::Callback<In, Out>` in the current scope |
| C016 | ProfileForm | T1 | signal;form;input | signal read/write | error: `or` is not a logical operator |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error: expected one of `.`, `;`, `?`, `}`, or an operator, found `{` |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0599]: no method named `key` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `HtmlElement<Textarea, (Class<&str>, _), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error[E0599]: no method named `key` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0599]: the method `join` exists for struct `Vec<{integer}>`, but its trait bounds were not satisfied |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0308]: `if` and `else` have incompatible types |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0599]: no method named `target_unchecked_into` found for struct `Event` in the current scope |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0599]: no method named `on_input` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0433]: cannot find module or crate `gloo` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0599]: no method named `call` found for struct `leptos::prelude::Callback<In, Out>` in the current scope |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0308]: mismatched types |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0599]: no method named `target_unchecked_into` found for struct `Event` in the current scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0433]: cannot find module or crate `gloo` in this scope |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0599]: no method named `target_unchecked_into` found for struct `Event` in the current scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error: this file contains an unclosed delimiter |

## Failure categories

- signal read/write: 8
- ownership/clone/closure: 4
- effect/timer/lifecycle: 2
- view! syntax: 1
- async/resource: 1
- context: 1
