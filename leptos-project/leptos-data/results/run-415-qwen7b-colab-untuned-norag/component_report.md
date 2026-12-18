# run-415-qwen7b-colab-untuned-norag — component report

**Compile@1:** 6/20 (30.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 3 | 4 | 75.0 |
| T2 | 1 | 5 | 20.0 |
| T3 | 1 | 4 | 25.0 |
| T4 | 1 | 4 | 25.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C016 ProfileForm (T1; signal;form;input)
- C020 Card (T1; props)
- C037 NavBar (T2; signal;list;class)
- C054 EffectDeps (T3; signal;effect)
- C069 ResourceFetch (T4; async;resource;input;conditional)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | signal read/write | error: unexpected closing delimiter: `}` |
| C035 | TitleGreeting | T2 | props;conditional | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `leptos::html::HtmlElement<Textarea, (Class<&str>, Attr<Placeholder, &str>), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error[E0599]: no method named `key` found for struct `leptos::html::HtmlElement<E, At, Ch>` in the current scope |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0599]: the method `join` exists for struct `Vec<{integer}>`, but its trait bounds were not satisfied |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0308]: mismatched types |
| C049 | EditableList | T3 | signal;list;conditional;input | signal read/write | error: this file contains an unclosed delimiter |
| C059 | StatsBar | T3 | signal;memo;input | ownership/clone/closure | error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0432]: unresolved imports `leptos::provide_context`, `leptos::use_context` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0599]: no method named `clear` found for enum `Result<T, E>` in the current scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0425]: cannot find value `items` in this scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0599]: no method named `clear` found for enum `Result<T, E>` in the current scope |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0308]: `if` and `else` have incompatible types |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0599]: the method `get` exists for struct `leptos::prelude::ReadSignal<VecDeque<Todo>>`, but its trait bounds were not satisfied |

## Failure categories

- ownership/clone/closure: 6
- signal read/write: 5
- effect/timer/lifecycle: 2
- context: 1
