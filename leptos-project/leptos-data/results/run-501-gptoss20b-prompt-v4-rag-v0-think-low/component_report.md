# run-501-gptoss20b-prompt-v4-rag-v0-think-low — component report

**Compile@1:** 9/20 (45.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 3 | 4 | 75.0 |
| T2 | 2 | 5 | 40.0 |
| T3 | 2 | 4 | 50.0 |
| T4 | 1 | 4 | 25.0 |
| T5 | 1 | 3 | 33.3 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C013 Parent (T1; props;callback;event)
- C020 Card (T1; props)
- C040 NoteSaver (T2; signal;input;conditional)
- C042 SortToggle (T2; signal;memo)
- C047 StepForm (T3; signal;conditional;input;disabled)
- C054 EffectDeps (T3; signal;effect)
- C078 IntervalTimer (T4; signal;effect;timer)
- C093 Wizard (T5; signal;memo;conditional;input;disabled)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C016 | ProfileForm | T1 | signal;form;input | signal read/write | error[E0308]: `if` and `else` have incompatible types |
| C035 | TitleGreeting | T2 | props;conditional | view! syntax | error[E0308]: `if` and `else` have incompatible types |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C059 | StatsBar | T3 | signal;memo;input | signal read/write | error[E0308]: mismatched types |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0433]: cannot find module or crate `gloo` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | context | error[E0282]: type annotations needed |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0382]: borrow of moved value: `items` |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0433]: cannot find module or crate `gloo` in this scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0277]: can't compare `Todo` with `Todo` |

## Failure categories

- ownership/clone/closure: 5
- signal read/write: 2
- view! syntax: 1
- async/resource: 1
- context: 1
- effect/timer/lifecycle: 1
