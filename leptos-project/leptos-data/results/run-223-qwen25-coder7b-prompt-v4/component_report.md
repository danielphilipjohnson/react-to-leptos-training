# run-223-qwen25-coder7b-prompt-v4 — component report

**Compile@1:** 4/20 (20.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 2 | 4 | 50.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 1 | 4 | 25.0 |
| T4 | 1 | 4 | 25.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C020 Card (T1; props)
- C054 EffectDeps (T3; signal;effect)
- C072 ThemeProvider (T4; context;props;signal)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | ownership/clone/closure | error[E0277]: expected an `FnMut(MouseEvent)` closure, found `leptos::prelude::Callback<()>` |
| C016 | ProfileForm | T1 | signal;form;input | ownership/clone/closure | error[E0308]: mismatched types |
| C035 | TitleGreeting | T2 | props;conditional | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0382]: use of moved value: `l` |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `leptos::html::HtmlElement<Textarea, (Class<&str>, Attr<Placeholder, &str>), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error[E0277]: the trait bound `&&str: IntoRender` is not satisfied |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0599]: the method `get` exists for tuple `(leptos::prelude::ReadSignal<Vec<{integer}>>, WriteSignal<Vec<{integer}>>)`, but its trait bounds were not satisfied |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0308]: mismatched types |
| C049 | EditableList | T3 | signal;list;conditional;input | signal read/write | error[E0308]: mismatched types |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0308]: mismatched types |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0433]: cannot find module or crate `reqwasm` in this scope |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0308]: mismatched types |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0599]: `()` is not an iterator |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | async/resource | error[E0433]: cannot find module or crate `reqwasm` in this scope |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0308]: `if` and `else` have incompatible types |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0658]: use of unstable library feature `str_as_str` |

## Failure categories

- ownership/clone/closure: 7
- signal read/write: 6
- async/resource: 2
- effect/timer/lifecycle: 1
