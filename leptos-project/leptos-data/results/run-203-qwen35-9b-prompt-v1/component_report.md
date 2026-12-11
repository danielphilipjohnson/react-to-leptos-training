# run-203-qwen35-9b-prompt-v1 — component report

**Compile@1:** 0/20 (0.0%)

## Per tier

| Tier | Pass | Total | % |
| --- | ---: | ---: | ---: |
| T1 | 0 | 4 | 0.0 |
| T2 | 0 | 5 | 0.0 |
| T3 | 0 | 4 | 0.0 |
| T4 | 0 | 4 | 0.0 |
| T5 | 0 | 3 | 0.0 |

## Passed components

- None

## Failed components

| ID | Component | Tier | Tags | Category | First error |
| --- | --- | --- | --- | --- | --- |
| C012 | DoubleCount | T1 | signal;memo;derived | signal read/write | error: expected one of `(`, `[`, or `{`, found `;` |
| C013 | Parent | T1 | props;callback;event | signal read/write | error: expected one of `(`, `[`, or `{`, found `;` |
| C016 | ProfileForm | T1 | signal;form;input | signal read/write | error: expected one of `(`, `[`, or `{`, found `;` |
| C020 | Card | T1 | props | view! syntax | error: cannot find attribute `component` in this scope |
| C035 | TitleGreeting | T2 | props;conditional | signal read/write | error: expected item, found `import` |
| C037 | NavBar | T2 | signal;list;class | effect/timer/lifecycle | error: mismatched closing delimiter: `}` |
| C040 | NoteSaver | T2 | signal;input;conditional | signal read/write | error: expected one of `,`, `::`, `as`, or `}`, found `!` |
| C041 | ChipToggle | T2 | signal;list;class | signal read/write | error[E0432]: unresolved imports `create_signal`, `create_memo`, `move_fn` |
| C042 | SortToggle | T2 | signal;memo | ownership/clone/closure | error[E0432]: unresolved imports `create_signal`, `create_memo` |
| C047 | StepForm | T3 | signal;conditional;input;disabled | signal read/write | error[E0432]: unresolved imports `create_signal`, `create_memo_signal`, `show_if_some`, `view`, `input`, `button`, `text`, `div`, `p` |
| C049 | EditableList | T3 | signal;list;conditional;input | effect/timer/lifecycle | error: expected `!`, found `::` |
| C054 | EffectDeps | T3 | signal;effect | effect/timer/lifecycle | error: cannot find macro `use_effective_pathname` in this scope |
| C059 | StatsBar | T3 | signal;memo;input | effect/timer/lifecycle | error[E0432]: unresolved imports `create_signal`, `create_memo`, `create_effect`, `show_if_some`, `view`, `input`, `button`, `div`, `p` |
| C069 | ResourceFetch | T4 | async;resource;input;conditional | async/resource | error: this file contains an unclosed delimiter |
| C072 | ThemeProvider | T4 | context;props;signal | signal read/write | error: expected identifier, found `:` |
| C078 | IntervalTimer | T4 | signal;effect;timer | effect/timer/lifecycle | error: cannot find macro `use_effective_pathname` in this scope |
| C085 | FilterSortCount | T4 | signal;memo;list;input | effect/timer/lifecycle | error: expected one of `.`, `;`, `?`, `}`, or an operator, found `,` |
| C089 | SearchResults | T5 | async;resource;memo;conditional;list | effect/timer/lifecycle | error: expected one of `!` or `::`, found `;` |
| C093 | Wizard | T5 | signal;memo;conditional;input;disabled | signal read/write | error[E0432]: unresolved imports `create_signal`, `create_memo` |
| C096 | MiniTodo | T5 | signal;memo;list;event;input;checkbox | signal read/write | error: expected identifier, found `:` |

## Failure categories

- signal read/write: 10
- effect/timer/lifecycle: 7
- view! syntax: 1
- ownership/clone/closure: 1
- async/resource: 1
