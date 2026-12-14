"""Verify every golden lib.rs compiles with the pinned grading crate."""
import glob, json, os, subprocess, sys
ROOT=os.path.dirname(os.path.abspath(__file__)); DATA=os.path.join(ROOT,"leptos-data")
GRADED=os.path.join(ROOT,"leptos-grade","src","graded.rs")
pairs=sorted(glob.glob(os.path.join(DATA,"pairs","C*","lib.rs")))
failures=[]
for path in pairs:
    cid=os.path.basename(os.path.dirname(path))
    open(GRADED,"w").write(open(path).read())
    proc=subprocess.run(["cargo","check","--quiet"],cwd=os.path.join(ROOT,"leptos-grade"),capture_output=True,text=True)
    print(cid,"pass" if proc.returncode==0 else "FAIL",flush=True)
    if proc.returncode:
        err=next((l for l in proc.stderr.splitlines() if l.startswith("error")),"")
        failures.append({"pair_id":cid,"error":err})
open(GRADED,"w").write(open(os.path.join(DATA,"pairs","C001","lib.rs")).read())
summary={"overall":f"{len(pairs)-len(failures)}/{len(pairs)}","failures":failures}
out=os.path.join(DATA,"results","golden-v1-verify"); os.makedirs(out,exist_ok=True)
json.dump(summary,open(os.path.join(out,"summary.json"),"w"),indent=2)
print(summary["overall"])
sys.exit(1 if failures else 0)
