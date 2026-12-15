# RAG audit: run-805-gptoss20b-prompt-v6full-think-low

- target run: `run-805-gptoss20b-prompt-v6full-think-low`  overall: **12/20** (compile@1)
- baseline `run-504-gptoss20b-prompt-v5-think-low`  overall: **9/20**
- baseline `run-801-gptoss20b-prompt-v6a-think-low`  overall: **?**

## Per held-out pair

| Pair | Tier | 504 | 801 | 805 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | ? | pass |  |  |
| C013 | T1 | pass | ? | pass |  |  |
| C016 | T1 | pass | ? | pass |  |  |
| C020 | T1 | pass | ? | pass |  |  |
| C035 | T2 | fail | ? | fail | closure FnOnce (E0525) |  |
| C037 | T2 | fail | ? | fail | if/else type mismatch (E0308) |  |
| C040 | T2 | pass | ? | pass |  |  |
| C041 | T2 | fail | ? | fail | if/else type mismatch (E0308) |  |
| C042 | T2 | fail | ? | pass |  |  |
| C047 | T3 | pass | ? | pass |  |  |
| C049 | T3 | fail | ? | fail | if/else type mismatch (E0308) |  |
| C054 | T3 | pass | ? | pass |  |  |
| C059 | T3 | pass | ? | fail | if/else type mismatch (E0308) |  |
| C069 | T4 | fail | ? | pass |  |  |
| C072 | T4 | fail | ? | pass |  |  |
| C078 | T4 | fail | ? | fail | variable shadowing / mismatched types |  |
| C085 | T4 | fail | ? | fail | moved value (E0382) |  |
| C089 | T5 | fail | ? | fail | syntax |  |
| C093 | T5 | pass | ? | pass |  |  |
| C096 | T5 | fail | ? | pass |  |  |

## Gained / lost vs baselines

- vs `run-504-gptoss20b-prompt-v5-think-low`: gained ['C042', 'C069', 'C072', 'C096']; lost ['C059']
- vs `run-801-gptoss20b-prompt-v6a-think-low`: gained ['C012', 'C013', 'C016', 'C020', 'C040', 'C042', 'C047', 'C054', 'C069', 'C072', 'C093', 'C096']; lost []

## Failure categories (target run)

- if/else type mismatch (E0308): 4
- closure FnOnce (E0525): 1
- variable shadowing / mismatched types: 1
- moved value (E0382): 1
- syntax: 1

## Retrieved ID frequency (target run)

