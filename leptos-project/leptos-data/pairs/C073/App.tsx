import { useState } from "react";

export default function TransferList() {
  const [left, setLeft] = useState(["a", "b", "c"]);
  const [right, setRight] = useState<string[]>([]);

  const move = (item: string, toRight: boolean) => {
    if (toRight) {
      setLeft((l) => l.filter((x) => x !== item));
      setRight((r) => [...r, item]);
    } else {
      setRight((r) => r.filter((x) => x !== item));
      setLeft((l) => [...l, item]);
    }
  };

  return (
    <div className="flex gap-4">
      <ul className="list-disc pl-5">
        {left.map((i) => (
          <li key={i}>
            {i}
            <button className="ml-2 text-slate-900 underline" onClick={() => move(i, true)}>
              →
            </button>
          </li>
        ))}
      </ul>
      <ul className="list-disc pl-5">
        {right.map((i) => (
          <li key={i}>
            <button className="mr-2 text-slate-900 underline" onClick={() => move(i, false)}>
              ←
            </button>
            {i}
          </li>
        ))}
      </ul>
    </div>
  );
}
