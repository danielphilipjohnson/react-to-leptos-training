# RAG audit: run-504-gptoss20b-prompt-v5-think-low

- target run: `run-504-gptoss20b-prompt-v5-think-low`  overall: **9/20** (compile@1)
- baseline `run-225-gptoss20b-prompt-v4-think-low`  overall: **9/20**
- baseline `run-503-gptoss20b-prompt-v5-rag-v1-think-low`  overall: **11/20**

## Per held-out pair

| Pair | Tier | 225 | 503 | 504 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | pass | pass |  |  |
| C013 | T1 | pass | pass | pass |  |  |
| C016 | T1 | pass | pass | pass |  |  |
| C020 | T1 | pass | pass | pass |  |  |
| C035 | T2 | fail | fail | fail | syntax |  |
| C037 | T2 | fail | fail | fail | moved value (E0382) |  |
| C040 | T2 | fail | pass | pass |  |  |
| C041 | T2 | fail | fail | fail | variable shadowing / mismatched types |  |
| C042 | T2 | pass | pass | fail | variable shadowing / mismatched types |  |
| C047 | T3 | pass | pass | pass |  |  |
| C049 | T3 | fail | fail | fail | syntax |  |
| C054 | T3 | pass | pass | pass |  |  |
| C059 | T3 | pass | fail | pass |  |  |
| C069 | T4 | fail | pass | fail | variable shadowing / mismatched types |  |
| C072 | T4 | fail | fail | fail | trait bound (E0277) |  |
| C078 | T4 | fail | pass | fail | variable shadowing / mismatched types |  |
| C085 | T4 | fail | fail | fail | moved value (E0382) |  |
| C089 | T5 | fail | fail | fail | other |  |
| C093 | T5 | pass | pass | pass |  |  |
| C096 | T5 | fail | fail | fail | syntax |  |

## Gained / lost vs baselines

- vs `run-225-gptoss20b-prompt-v4-think-low`: gained ['C040']; lost ['C042']
- vs `run-503-gptoss20b-prompt-v5-rag-v1-think-low`: gained ['C059']; lost ['C042', 'C069', 'C078']

## Failure categories (target run)

- variable shadowing / mismatched types: 4
- syntax: 3
- moved value (E0382): 2
- trait bound (E0277): 1
- other: 1

## Retrieved ID frequency (target run)

