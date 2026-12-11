# run-202-qwen25-coder7b-prompt-v2 — component report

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
| C013 | Parent | T1 | props;callback;event | ownership/clone/closure | error[E0277]: expected an `FnMut(MouseEvent)` closure, found `leptos::prelude::Callback<()>` |
| C016 | ProfileForm | T1 | signal;form;input | ownership/clone/closure | error[E0615]: attempted to take value of method `target` on type `Event` |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error: expected one of `!`, `(`, `+`, `::`, `<`, `>`, or `as`, found `class` |
| C037 | NavBar | T2 | signal;list;class | signal read/write | error[E0425]: cannot find value `links` in this scope |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `HtmlElement<Textarea, (Class<&str>, Attr<_, _>), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error: expected item, found keyword `let` |
| C042 | SortToggle | T2 | signal;memo | signal read/write | error[E0600]: cannot apply unary operator `!` to type `&mut bool` |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0425]: cannot find type `HtmlInputElement` in this scope |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0599]: the method `get` exists for struct `leptos::prelude::ReadSignal<Vec<Item>>`, but its trait bounds were not satisfied |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0308]: mismatched types |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error: this file contains an unclosed delimiter |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0425]: cannot find value `ThemeContext` in module `::leptos::tachys::html::element` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0425]: cannot find function `setInterval` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error: expected item, found keyword `let` |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error: struct literal body without path |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0599]: no method named `target_value` found for struct `Event` in the current scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error[E0425]: cannot find type `AtomicU32` in this scope |

## Failure categories

- signal read/write: 8
- ownership/clone/closure: 4
- effect/timer/lifecycle: 2
- view! syntax: 1
- async/resource: 1
- context: 1
