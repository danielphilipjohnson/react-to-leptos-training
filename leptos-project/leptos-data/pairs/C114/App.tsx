import { useEffect, useState } from "react";

export default function CountdownTimer() {
  const [seconds, setSeconds] = useState(10);
  const [running, setRunning] = useState(true);

  useEffect(() => {
    if (!running || seconds <= 0) return;
    const interval = setInterval(() => {
      setSeconds((s) => Math.max(0, s - 1));
    }, 1000);
    return () => clearInterval(interval);
  }, [running, seconds]);

  return (
    <div className="flex items-center gap-2">
      <span className="w-16 font-mono text-slate-900">
        {seconds > 0 ? `${seconds}s` : "Done!"}
      </span>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setRunning((r) => !r)}
        disabled={seconds <= 0}
      >
        {running ? "Pause" : "Resume"}
      </button>
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        onClick={() => {
          setSeconds(10);
          setRunning(true);
        }}
      >
        Reset
      </button>
    </div>
  );
}
