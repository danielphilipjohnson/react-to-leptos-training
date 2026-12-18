# Behaviour v1 (native SSR execution): run-805-gptoss20b-prompt-v6full-think-low

**Pairs:** {"fail": 3, "pass": 7, "error": 7, "deferred": 3}  
**Steps:** 33 executed (4 failed), 54 deferred to browser (v2)

| Pair | Title | Status | Steps (exec/fail/deferred) | Failed assertions |
| --- | --- | --- | --- | --- |
| C012 | DoubleCount | fail | 2/1/2 | text_contains `+1` |
| C013 | Parent | pass | 2/0/2 |  |
| C016 | ProfileForm | fail | 4/1/3 | text_contains `Full name:` |
| C020 | Card | pass | 3/0/0 |  |
| C035 | TitleGreeting | error | 0/0/0 |  |

  - error: error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce`
| C037 | NavBar | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C040 | NoteSaver | pass | 3/0/3 |  |
| C041 | ChipToggle | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C042 | SortToggle | pass | 2/0/2 |  |
| C047 | StepForm | pass | 4/0/3 |  |
| C049 | EditableList | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C054 | EffectDeps | fail | 2/2/3 | text_contains `Count: 1`; text_contains `Last doubled: 2` |
| C059 | StatsBar | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C069 | ResourceFetch | deferred | 0/0/4 |  |
| C072 | ThemeProvider | deferred | 0/0/5 |  |
| C078 | IntervalTimer | error | 0/0/0 |  |

  - error: error[E0599]: no method named `clear` found for enum `Result<T, E>` in the current scope
| C085 | FilterSortCount | error | 0/0/0 |  |

  - error: error[E0382]: use of moved value: `items`
| C089 | SearchResults | deferred | 0/0/6 |  |
| C093 | Wizard | pass | 4/0/8 |  |
| C096 | MiniTodo | pass | 7/0/13 |  |
