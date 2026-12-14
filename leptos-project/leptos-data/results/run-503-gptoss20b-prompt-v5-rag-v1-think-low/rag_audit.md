# RAG audit: run-503-gptoss20b-prompt-v5-rag-v1-think-low

- target run: `run-503-gptoss20b-prompt-v5-rag-v1-think-low`  overall: **11/20** (compile@1)
- baseline `run-225-gptoss20b-prompt-v4-think-low`  overall: **9/20**
- baseline `run-501-gptoss20b-prompt-v4-rag-v0-think-low`  overall: **9/20**
- baseline `run-502-gptoss20b-prompt-v4-rag-v1-think-low`  overall: **9/20**

## Per held-out pair

| Pair | Tier | 225 | 501 | 502 | 503 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | pass | pass | pass |  | C008(train-pair), C029(train-pair), C064(train-pair), C079(train-pair) |
| C013 | T1 | pass | pass | fail | pass |  | C008(train-pair), C029(train-pair), C001(train-pair), C064(train-pair) |
| C016 | T1 | pass | fail | pass | pass |  | C100(train-pair), C064(train-pair), C079(train-pair), C088(train-pair) |
| C020 | T1 | pass | pass | pass | pass |  | C024(train-pair), C058(train-pair), C100(train-pair), C064(train-pair) |
| C035 | T2 | fail | fail | fail | fail | if/else type mismatch (E0308) | C003(train-pair), C100(train-pair), C064(train-pair), C079(train-pair) |
| C037 | T2 | fail | fail | fail | fail | moved value (E0382) | C073(train-pair), C100(train-pair), C025(train-pair), C074(train-pair) |
| C040 | T2 | fail | pass | pass | pass |  | C100(train-pair), C064(train-pair), C079(train-pair), C094(train-pair) |
| C041 | T2 | fail | fail | fail | fail | moved value (E0382) | C064(train-pair), C099(train-pair), C073(train-pair), C100(train-pair) |
| C042 | T2 | pass | pass | pass | pass |  | C073(train-pair), C100(train-pair), C064(train-pair), C099(train-pair) |
| C047 | T3 | pass | pass | pass | pass |  | C064(train-pair), C079(train-pair), C100(train-pair), C004(train-pair) |
| C049 | T3 | fail | fail | fail | fail | closure FnOnce (E0525) | C099(train-pair), C077(train-pair), C064(train-pair), C004(train-pair) |
| C054 | T3 | pass | pass | pass | pass |  | book:async_resources.md:(book), C008(train-pair), C029(train-pair), C084(train-pair) |
| C059 | T3 | pass | fail | fail | fail | if/else type mismatch (E0308) | C099(train-pair), C064(train-pair), C100(train-pair), C094(train-pair) |
| C069 | T4 | fail | fail | fail | pass |  | book:async_resources.md:(book), C084(train-pair), C099(train-pair), C100(train-pair) |
| C072 | T4 | fail | fail | fail | fail | type annotations needed (E0282) | C083(train-pair), C100(train-pair), C064(train-pair), C004(train-pair) |
| C078 | T4 | fail | pass | pass | pass |  | C080(train-pair), C075(train-pair), C084(train-pair), book:async_resources.md:(book) |
| C085 | T4 | fail | fail | fail | fail | moved value (E0382) | C100(train-pair), C064(train-pair), C099(train-pair), C079(train-pair) |
| C089 | T5 | fail | fail | fail | fail | syntax | book:async_resources.md:(book), C084(train-pair), C099(train-pair), C100(train-pair) |
| C093 | T5 | pass | pass | pass | pass |  | C064(train-pair), C100(train-pair), C079(train-pair), C004(train-pair) |
| C096 | T5 | fail | fail | fail | fail | trait bound (E0277) | C099(train-pair), C034(train-pair), C045(train-pair), C064(train-pair) |

## Gained / lost vs baselines

- vs `run-225-gptoss20b-prompt-v4-think-low`: gained ['C040', 'C069', 'C078']; lost ['C059']
- vs `run-501-gptoss20b-prompt-v4-rag-v0-think-low`: gained ['C016', 'C069']; lost []
- vs `run-502-gptoss20b-prompt-v4-rag-v1-think-low`: gained ['C013', 'C069']; lost []

## Failure categories (target run)

- moved value (E0382): 3
- if/else type mismatch (E0308): 2
- closure FnOnce (E0525): 1
- type annotations needed (E0282): 1
- syntax: 1
- trait bound (E0277): 1

## Retrieved ID frequency (target run)

- C064(train-pair): 15
- C100(train-pair): 14
- C099(train-pair): 8
- C079(train-pair): 7
- C004(train-pair): 4
- book:async_resources.md:(book): 4
- C084(train-pair): 4
- C008(train-pair): 3
- C029(train-pair): 3
- C073(train-pair): 3
- C094(train-pair): 2
- C001(train-pair): 1
- C088(train-pair): 1
- C024(train-pair): 1
- C058(train-pair): 1
