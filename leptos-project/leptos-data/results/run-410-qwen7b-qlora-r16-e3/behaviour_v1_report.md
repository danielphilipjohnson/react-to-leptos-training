# Behaviour v1 (native SSR execution): run-410-qwen7b-qlora-r16-e3

**Pairs:** {"pass": 6, "error": 10, "fail": 1, "deferred": 3}  
**Steps:** 21 executed (1 failed), 37 deferred to browser (v2)

| Pair | Title | Status | Steps (exec/fail/deferred) | Failed assertions |
| --- | --- | --- | --- | --- |
| C012 | DoubleCount | pass | 2/0/2 |  |
| C013 | Parent | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C016 | ProfileForm | error | 0/0/0 |  |

  - error: error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments
| C020 | Card | pass | 3/0/0 |  |
| C035 | TitleGreeting | error | 0/0/0 |  |

  - error: error[E0382]: use of moved value: `name`
| C037 | NavBar | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C040 | NoteSaver | pass | 3/0/3 |  |
| C041 | ChipToggle | error | 0/0/0 |  |

  - error: error[E0308]: mismatched types
| C042 | SortToggle | error | 0/0/0 |  |

  - error: error[E0599]: no method named `join` found for unit type `()` in the current scope
| C047 | StepForm | pass | 4/0/3 |  |
| C049 | EditableList | error | 0/0/0 |  |

  - error: error[E0308]: `if` and `else` have incompatible types
| C054 | EffectDeps | pass | 2/0/3 |  |
| C059 | StatsBar | fail | 3/1/3 | text_contains `n=2 sum=6 avg=3.0` |
| C069 | ResourceFetch | deferred | 0/0/4 |  |
| C072 | ThemeProvider | deferred | 0/0/5 |  |
| C078 | IntervalTimer | error | 0/0/0 |  |

  - error: error[E0433]: cannot find type `Duration` in this scope
| C085 | FilterSortCount | error | 0/0/0 |  |

  - error: error[E0425]: cannot find value `items` in this scope
| C089 | SearchResults | deferred | 0/0/6 |  |
| C093 | Wizard | pass | 4/0/8 |  |
| C096 | MiniTodo | error | 0/0/0 |  |

  - error: error[E0425]: cannot find value `next_id` in this scope
