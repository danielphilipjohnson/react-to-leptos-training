import { useEffect, useRef, useState } from "react";

export default function PreviousValue() {
  const [value, setValue] = useState(0);
  const [previous, setPrevious] = useState(0);
  const prevRef = useRef(0);

  useEffect(() => {
    setPrevious(prevRef.current);
    prevRef.current = value;
  }, [value]);

  return (
    <div>
      <p className="text-slate-700">Current: {value}</p>
      <p className="text-slate-500">Previous: {previous}</p>
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setValue((v) => v + 1)}
      >
        Increment
      </button>
    </div>
  );
}
