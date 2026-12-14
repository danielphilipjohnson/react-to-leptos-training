# RAG audit: run-501-gptoss20b-prompt-v4-rag-v0-think-low

- target run: `run-501-gptoss20b-prompt-v4-rag-v0-think-low`  overall: **9/20** (compile@1)
- baseline `run-225-gptoss20b-prompt-v4-think-low`  overall: **9/20**

## Per held-out pair

| Pair | Tier | 225 | 501 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | pass |  | C008(train-pair), C029(train-pair), C064(train-pair) |
| C013 | T1 | pass | pass |  | C008(train-pair), C029(train-pair), C001(train-pair) |
| C016 | T1 | pass | fail | if/else type mismatch (E0308) | C100(train-pair), C064(train-pair), C067(train-pair) |
| C020 | T1 | pass | pass |  | C024(train-pair), C058(train-pair), C100(train-pair) |
| C035 | T2 | fail | fail | if/else type mismatch (E0308) | C003(train-pair), C087(train-pair), C100(train-pair) |
| C037 | T2 | fail | fail | closure FnOnce (E0525) | C100(train-pair), C064(train-pair), C079(train-pair) |
| C040 | T2 | fail | pass |  | C100(train-pair), C064(train-pair), C079(train-pair) |
| C041 | T2 | fail | fail | closure FnOnce (E0525) | C064(train-pair), C079(train-pair), C100(train-pair) |
| C042 | T2 | pass | pass |  | C100(train-pair), C064(train-pair), C079(train-pair) |
| C047 | T3 | pass | pass |  | C064(train-pair), C079(train-pair), C100(train-pair) |
| C049 | T3 | fail | fail | closure FnOnce (E0525) | C004(train-pair), C099(train-pair), C073(train-pair) |
| C054 | T3 | pass | pass |  | C008(train-pair), C029(train-pair), C064(train-pair) |
| C059 | T3 | pass | fail | if/else type mismatch (E0308) | C064(train-pair), C004(train-pair), C100(train-pair) |
| C069 | T4 | fail | fail | external-crate (gloo/wasm_bindgen) | C073(train-pair), C100(train-pair), C004(train-pair) |
| C072 | T4 | fail | fail | type annotations needed (E0282) | C010(train-pair), C100(train-pair), C064(train-pair) |
| C078 | T4 | fail | pass |  | C080(train-pair), C064(train-pair), C079(train-pair) |
| C085 | T4 | fail | fail | moved value (E0382) | C100(train-pair), C026(train-pair), C064(train-pair) |
| C089 | T5 | fail | fail | external-crate (gloo/wasm_bindgen) | C004(train-pair), C073(train-pair), C084(train-pair) |
| C093 | T5 | pass | pass |  | C064(train-pair), C100(train-pair), C079(train-pair) |
| C096 | T5 | fail | fail | trait bound (E0277) | C099(train-pair), C064(train-pair), C004(train-pair) |

## Gained / lost vs baselines

- vs `run-225-gptoss20b-prompt-v4-think-low`: gained ['C040', 'C078']; lost ['C016', 'C059']

## Failure categories (target run)

- if/else type mismatch (E0308): 3
- closure FnOnce (E0525): 3
- external-crate (gloo/wasm_bindgen): 2
- type annotations needed (E0282): 1
- moved value (E0382): 1
- trait bound (E0277): 1

## Retrieved ID frequency (target run)

- C064(train-pair): 14
- C100(train-pair): 13
- C079(train-pair): 7
- C004(train-pair): 5
- C008(train-pair): 3
- C029(train-pair): 3
- C073(train-pair): 3
- C099(train-pair): 2
- C001(train-pair): 1
- C067(train-pair): 1
- C024(train-pair): 1
- C058(train-pair): 1
- C003(train-pair): 1
- C087(train-pair): 1
- C010(train-pair): 1
