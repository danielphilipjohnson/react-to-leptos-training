# RAG audit: run-801-gptoss20b-prompt-v6a-think-low

- target run: `run-801-gptoss20b-prompt-v6a-think-low`  overall: **8/20** (compile@1)
- baseline `run-504-gptoss20b-prompt-v5-think-low`  overall: **9/20**
- baseline `run-225-gptoss20b-prompt-v4-think-low`  overall: **9/20**

## Per held-out pair

| Pair | Tier | 504 | 225 | 801 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | pass | pass |  |  |
| C013 | T1 | pass | pass | pass |  |  |
| C016 | T1 | pass | pass | fail | variable shadowing / mismatched types |  |
| C020 | T1 | pass | pass | pass |  |  |
| C035 | T2 | fail | fail | fail | closure FnOnce (E0525) |  |
| C037 | T2 | fail | fail | fail | other |  |
| C040 | T2 | pass | fail | pass |  |  |
| C041 | T2 | fail | fail | fail | moved value (E0382) |  |
| C042 | T2 | fail | pass | fail | variable shadowing / mismatched types |  |
| C047 | T3 | pass | pass | pass |  |  |
| C049 | T3 | fail | fail | fail | closure FnOnce (E0525) |  |
| C054 | T3 | pass | pass | pass |  |  |
| C059 | T3 | pass | pass | fail | if/else type mismatch (E0308) |  |
| C069 | T4 | fail | fail | fail | other |  |
| C072 | T4 | fail | fail | pass |  |  |
| C078 | T4 | fail | fail | fail | variable shadowing / mismatched types |  |
| C085 | T4 | fail | fail | fail | moved value (E0382) |  |
| C089 | T5 | fail | fail | fail | other |  |
| C093 | T5 | pass | pass | pass |  |  |
| C096 | T5 | fail | fail | fail | syntax |  |

## Gained / lost vs baselines

- vs `run-504-gptoss20b-prompt-v5-think-low`: gained ['C072']; lost ['C016', 'C059']
- vs `run-225-gptoss20b-prompt-v4-think-low`: gained ['C040', 'C072']; lost ['C016', 'C042', 'C059']

## Failure categories (target run)

- variable shadowing / mismatched types: 3
- other: 3
- closure FnOnce (E0525): 2
- moved value (E0382): 2
- if/else type mismatch (E0308): 1
- syntax: 1

## Retrieved ID frequency (target run)

