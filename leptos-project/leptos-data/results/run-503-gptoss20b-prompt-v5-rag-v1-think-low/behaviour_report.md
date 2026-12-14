# Behaviour report: run-503-gptoss20b-prompt-v5-rag-v1-think-low

**behaviour pass: 10/20** (compile-pass AND all applicable static checks)

| Pair | Tier | Compile | Static | Behaviour | Failed checks | Spec |
| --- | --- | --- | --- | --- | --- | --- |
| C012 | T1 | pass | 2/2 | pass |  | click +1 once -> '4 x 2 = 8' (was '3 x 2 = 6') |
| C013 | T1 | pass | 3/3 | pass |  | click Increment -> 'Count: 0' becomes 'Count: 1' |
| C016 | T1 | pass | 2/2 | pass |  | type 'Ada'/'Lovelace' -> 'Full name: Ada Lovelace'; empty -> em dash |
| C020 | T1 | pass | 1/1 | pass |  | renders title and body props verbatim |
| C035 | T2 | fail | 2/2 | fail |  | formal=true -> h1 'Good day, X.'; formal=false -> 'Hey X!' |
| C037 | T2 | fail | 4/4 | fail |  | click 'About' -> About button gets active underline class |
| C040 | T2 | pass | 5/5 | pass |  | type draft, click Save -> 'Saved: <draft>' appears |
| C041 | T2 | fail | 4/4 | fail |  | click 'wasm' -> chip gets dark class; click again -> reverts |
| C042 | T2 | pass | 3/3 | pass |  | click sort -> '1, 3, 4, 7' becomes '7, 4, 3, 1' |
| C047 | T3 | pass | 5/5 | pass |  | Next disabled when empty; type name -> Next -> 'Hello, <name>!' |
| C049 | T3 | fail | 6/6 | fail |  | click Edit on 'Alpha' -> input appears; change + Save -> text updated |
| C054 | T3 | pass | 2/2 | pass |  | click count -> 'Last doubled' tracks count*2 |
| C059 | T3 | fail | 5/5 | fail |  | add 6 -> 'n=3 sum=12 avg=4.0' |
| C069 | T4 | pass | 4/5 | fail | list rendering uses <For> | type in search -> Loading... then 3 results for query |
| C072 | T4 | fail | 4/4 | fail |  | click toggle -> container flips dark/light classes, label swaps |
| C078 | T4 | pass | 5/5 | pass |  | Start -> seconds increment each second; Stop halts; Reset -> 0s |
| C085 | T4 | fail | 5/5 | fail |  | filter 'a' -> 2 of 4 shown; A-Z/Z-A toggles order |
| C089 | T5 | fail | 2/5 | fail | inputs bound (prop:value + on:input + event_target_value) (tsx inputs=1, rs prop:value=1 on:input=0); list rendering use | type 'rust' -> Searching... then 2 results; clear -> no list |
| C093 | T5 | pass | 5/5 | pass |  | Next disabled until valid email, then until name>=2 chars, then Done panel |
| C096 | T5 | fail | 7/7 | fail |  | add two todos -> filter active/done switches list; check one -> done filter show |
