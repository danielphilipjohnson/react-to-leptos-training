# run-410-qwen7b-qlora-r16-e3 — component report

**Compile@1:** 9/20 (45.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 2 | 4 | 50.0 |
| T2 | 1 | 5 | 20.0 |
| T3 | 3 | 4 | 75.0 |
| T4 | 2 | 4 | 50.0 |
| T5 | 1 | 3 | 33.3 |

## Passed components

- C012 DoubleCount (T1; signal;memo;derived)
- C020 Card (T1; props)
- C040 NoteSaver (T2; signal;input;conditional)
- C047 StepForm (T3; signal;conditional;input;disabled)
- C054 EffectDeps (T3; signal;effect)
- C059 StatsBar (T3; signal;memo;input)
- C069 ResourceFetch (T4; async;resource;input;conditional)
- C072 ThemeProvider (T4; context;props;signal)
- C093 Wizard (T5; signal;memo;conditional;input;disabled)

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C013 | Parent | T1 | props;callback;event | signal read/write | error[E0308]: mismatched types |
| C016 | ProfileForm | T1 | signal;form;input | ownership/clone/closure | error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments |
| C035 | TitleGreeting | T2 | props;conditional | ownership/clone/closure | error[E0382]: use of moved value: `name` |
| C037 | NavBar | T2 | signal;list;class | ownership/clone/closure | error[E0308]: mismatched types |
| C041 | ChipToggle | T2 | signal;list;class | ownership/clone/closure | error[E0308]: mismatched types |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0599]: no method named `join` found for unit type `()` in the current scope |
| C049 | EditableList | T3 | signal;list;conditional;input | signal read/write | error[E0308]: `if` and `else` have incompatible types |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error[E0433]: cannot find type `Duration` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | ownership/clone/closure | error[E0425]: cannot find value `items` in this scope |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error[E0425]: cannot find value `handle` in this scope |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | ownership/clone/closure | error[E0425]: cannot find value `next_id` in this scope |

## Failure categories

- ownership/clone/closure: 7
- signal read/write: 2
- effect/timer/lifecycle: 2
