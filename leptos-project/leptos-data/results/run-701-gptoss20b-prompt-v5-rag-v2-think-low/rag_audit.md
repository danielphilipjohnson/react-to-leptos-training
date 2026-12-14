# RAG audit: run-701-gptoss20b-prompt-v5-rag-v2-think-low

- target run: `run-701-gptoss20b-prompt-v5-rag-v2-think-low`  overall: **11/20** (compile@1)
- baseline `run-503-gptoss20b-prompt-v5-rag-v1-think-low`  overall: **11/20**
- baseline `run-504-gptoss20b-prompt-v5-think-low`  overall: **9/20**

## Per held-out pair

| Pair | Tier | 503 | 504 | 701 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | pass | pass |  | C008(train-pair), C029(train-pair), exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar) |
| C013 | T1 | pass | pass | fail | syntax | exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar), C008(train-pair), C029(train-pair) |
| C016 | T1 | pass | pass | fail | if/else type mismatch (E0308) | exemplar:ex-update-no-sh(exemplar), C100(train-pair), C064(train-pair), C079(train-pair) |
| C020 | T1 | pass | pass | pass |  | C024(train-pair), C058(train-pair), C100(train-pair), C064(train-pair) |
| C035 | T2 | fail | fail | fail | if/else type mismatch (E0308) | exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar), C003(train-pair), C100(train-pair) |
| C037 | T2 | fail | fail | pass |  | exemplar:ex-for-row-mult(exemplar), exemplar:ex-update-no-sh(exemplar), C073(train-pair), C100(train-pair) |
| C040 | T2 | pass | pass | pass |  | C100(train-pair), C064(train-pair), C079(train-pair), exemplar:ex-update-no-sh(exemplar) |
| C041 | T2 | fail | fail | pass |  | exemplar:ex-for-row-mult(exemplar), exemplar:ex-update-no-sh(exemplar), C064(train-pair), C099(train-pair) |
| C042 | T2 | pass | fail | pass |  | exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar), C073(train-pair), C100(train-pair) |
| C047 | T3 | pass | pass | pass |  | exemplar:ex-update-no-sh(exemplar), C064(train-pair), C079(train-pair), C100(train-pair) |
| C049 | T3 | fail | fail | fail | closure FnOnce (E0525) | exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar), C099(train-pair), C077(train-pair) |
| C054 | T3 | pass | pass | pass |  | exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar), book:async_resources.md:(book), C008(train-pair) |
| C059 | T3 | fail | pass | pass |  | exemplar:ex-update-no-sh(exemplar), C099(train-pair), exemplar:ex-for-row-mult(exemplar), C100(train-pair) |
| C069 | T4 | pass | fail | fail | if/else type mismatch (E0308) | exemplar:ex-update-no-sh(exemplar), book:async_resources.md:(book), C084(train-pair), exemplar:ex-for-row-mult(exemplar) |
| C072 | T4 | fail | fail | fail | type annotations needed (E0282) | exemplar:ex-update-no-sh(exemplar), C083(train-pair), C100(train-pair), C064(train-pair) |
| C078 | T4 | pass | fail | pass |  | C080(train-pair), C075(train-pair), exemplar:ex-update-no-sh(exemplar), exemplar:ex-for-row-mult(exemplar) |
| C085 | T4 | fail | fail | fail | moved value (E0382) | exemplar:ex-update-no-sh(exemplar), C100(train-pair), exemplar:ex-for-row-mult(exemplar), C064(train-pair) |
| C089 | T5 | fail | fail | fail | other | exemplar:ex-update-no-sh(exemplar), book:async_resources.md:(book), C084(train-pair), exemplar:ex-for-row-mult(exemplar) |
| C093 | T5 | pass | pass | pass |  | exemplar:ex-update-no-sh(exemplar), C064(train-pair), C100(train-pair), C079(train-pair) |
| C096 | T5 | fail | fail | fail | variable shadowing / mismatched types | C099(train-pair), exemplar:ex-update-no-sh(exemplar), C034(train-pair), C045(train-pair) |

## Gained / lost vs baselines

- vs `run-503-gptoss20b-prompt-v5-rag-v1-think-low`: gained ['C037', 'C041', 'C059']; lost ['C013', 'C016', 'C069']
- vs `run-504-gptoss20b-prompt-v5-think-low`: gained ['C037', 'C041', 'C042', 'C078']; lost ['C013', 'C016']

## Failure categories (target run)

- if/else type mismatch (E0308): 3
- syntax: 1
- closure FnOnce (E0525): 1
- type annotations needed (E0282): 1
- moved value (E0382): 1
- other: 1
- variable shadowing / mismatched types: 1

## Retrieved ID frequency (target run)

- exemplar:ex-update-no-sh(exemplar): 19
- exemplar:ex-for-row-mult(exemplar): 13
- C100(train-pair): 11
- C064(train-pair): 8
- C079(train-pair): 4
- C099(train-pair): 4
- C008(train-pair): 3
- book:async_resources.md:(book): 3
- C029(train-pair): 2
- C073(train-pair): 2
- C084(train-pair): 2
- C024(train-pair): 1
- C058(train-pair): 1
- C003(train-pair): 1
- C077(train-pair): 1
