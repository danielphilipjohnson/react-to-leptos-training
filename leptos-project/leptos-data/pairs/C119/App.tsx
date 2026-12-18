import { useState } from "react";

function ColorButton({ onPick }: { onPick: (color: string) => void }) {
  return (
    <button
      className="rounded bg-slate-900 px-3 py-1.5 text-white"
      onClick={() => onPick("teal")}
    >
      Pick teal
    </button>
  );
}

function ResetButton({ onReset }: { onReset: () => void }) {
  return (
    <button
      className="rounded bg-slate-200 px-3 py-1.5"
      onClick={() => onReset()}
    >
      Reset count
    </button>
  );
}

export default function CallbackChain() {
  const [lastColor, setLastColor] = useState("none");
  const [count, setCount] = useState(0);

  const handlePick = (color: string) => {
    setLastColor(color);
    setCount((c) => c + 1);
  };

  const handleReset = () => {
    setCount(0);
  };

  return (
    <div>
      <p className="text-slate-700">
        Last color: {lastColor} — fired {count} times
      </p>
      <div className="mt-2 flex gap-2">
        <ColorButton onPick={handlePick} />
        <ResetButton onReset={handleReset} />
      </div>
    </div>
  );
}
