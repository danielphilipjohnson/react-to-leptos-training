# run-603-gemma4-12b-prompt-v3 — component report

**Compile@1:** 9/20 (45.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 4 | 4 | 100.0 |
| T2 | 2 | 5 | 40.0 |
| T3 | 2 | 4 | 50.0 |
| T4 | 1 | 4 | 25.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C013 Parent (T1; props;callback;event)
- C016 ProfileForm (T1; signal;form;input)
- C020 Card (T1; props)
- C040 NoteSaver (T2; signal;input;conditional)
- C042 SortToggle (T2; signal;memo)
- C054 EffectDeps (T3; signal;effect)
- C059 StatsBar (T3; signal;memo;input)
- C085 FilterSortCount (T4; signal;memo;list;input)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C035 | TitleGreeting | T2 | props;conditional | ownership/clone/closure | error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce` |
| C037 | NavBar | T2 | signal;list;class | signal read/write | error: missing type for `const` item |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error: missing type for `const` item |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error: wrong close tag found |
| C049 | EditableList | T3 | signal;list;conditional;input | ownership/clone/closure | error: comparison operators cannot be chained |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error[E0433]: cannot find module or crate `reqwest` in this scope |
| C072 | ThemeProvider | T4 | context;props;signal | format/prose/markdown | error: unknown start of token: ` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0308]: mismatched types |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0433]: cannot find module or crate `reqwest` in this scope |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0061]: this method takes 1 argument but 0 arguments were supplied |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0382]: use of moved value: `f_str` |

## Failure categories

- signal read/write: 4
- ownership/clone/closure: 3
- effect/timer/lifecycle: 2
- async/resource: 1
- format/prose/markdown: 1
