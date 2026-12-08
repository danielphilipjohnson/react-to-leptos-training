import { useEffect, useState } from "react";

export default function Stopwatch() {
  const [seconds, setSeconds] = useState(0);
  const [running, setRunning] = useState(false);

  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => setSeconds((s) => s + 1), 1000);
    return () => clearInterval(id);
  }, [running]);

  return (
    <div className="flex items-center gap-2">
      <span className="w-16 font-mono text-slate-900">{seconds}s</span>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setRunning((r) => !r)}>
        {running ? "Pause" : "Start"}
      </button>
    </div>
  );
}
