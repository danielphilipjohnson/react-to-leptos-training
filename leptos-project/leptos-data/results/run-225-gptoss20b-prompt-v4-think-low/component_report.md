# run-225-gptoss20b-prompt-v4-think-low — component report

**Compile@1:** 9/20 (45.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 4 | 4 | 100.0 |
| T2 | 1 | 5 | 20.0 |
| T3 | 3 | 4 | 75.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 1 | 3 | 33.3 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C013 Parent (T1; props;callback;event)
- C016 ProfileForm (T1; signal;form;input)
- C020 Card (T1; props)
- C042 SortToggle (T2; signal;memo)
- C047 StepForm (T3; signal;conditional;input;disabled)
- C054 EffectDeps (T3; signal;effect)
- C059 StatsBar (T3; signal;memo;input)
- C093 Wizard (T5; signal;memo;conditional;input;disabled)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C035 | TitleGreeting | T2 | props;conditional | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0382]: use of moved value: `l_clone` |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error[E0599]: no method named `value` found for struct `HtmlElement<Textarea, (Class<&str>, _), ()>` in the current scope |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error: expected identifier, found keyword `move` |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0425]: cannot find function `fetch` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0308]: mismatched types |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0308]: mismatched types |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0382]: use of moved value: `items` |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | async/resource | error[E0432]: unresolved import `wasm_bindgen` |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0277]: the trait bound `graded::Filter: Eq` is not satisfied |

## Failure categories

- ownership/clone/closure: 5
- signal read/write: 2
- async/resource: 2
- context: 1
- effect/timer/lifecycle: 1
