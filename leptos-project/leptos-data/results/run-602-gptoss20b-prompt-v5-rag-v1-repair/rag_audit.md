# RAG audit: run-602-gptoss20b-prompt-v5-rag-v1-repair

- target run: `run-602-gptoss20b-prompt-v5-rag-v1-repair`  overall: **4/11** (compile@1)
- baseline `run-502-gptoss20b-prompt-v4-rag-v1-think-low`  overall: **9/20**

## Per held-out pair

| Pair | Tier | 502 | 602 | Error category | Retrieved IDs |
| --- | --- | --- | --- | --- | --- |
| C013 | T1 | fail | pass |  |  |
| C035 | T2 | fail | fail | closure FnOnce (E0525) |  |
| C037 | T2 | fail | fail | moved value (E0382) |  |
| C041 | T2 | fail | fail | moved value (E0382) |  |
| C049 | T3 | fail | fail | moved value (E0382) |  |
| C059 | T3 | fail | pass |  |  |
| C069 | T4 | fail | fail | variable shadowing / mismatched types |  |
| C072 | T4 | fail | fail | type annotations needed (E0282) |  |
| C085 | T4 | fail | pass |  |  |
| C089 | T5 | fail | pass |  |  |
| C096 | T5 | fail | fail | moved value (E0382) |  |

## Gained / lost vs baselines

- vs `run-502-gptoss20b-prompt-v4-rag-v1-think-low`: gained ['C013', 'C059', 'C085', 'C089']; lost []

## Failure categories (target run)

- moved value (E0382): 4
- closure FnOnce (E0525): 1
- variable shadowing / mismatched types: 1
- type annotations needed (E0282): 1

## Retrieved ID frequency (target run)

