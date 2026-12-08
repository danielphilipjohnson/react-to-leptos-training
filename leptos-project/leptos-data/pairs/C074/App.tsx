import { useState } from "react";

type Card = { id: number; title: string; col: string };

export default function TwoColumnMove() {
  const [cards, setCards] = useState<Card[]>([
    { id: 0, title: "Task 1", col: "todo" },
    { id: 1, title: "Task 2", col: "todo" },
    { id: 2, title: "Done 1", col: "done" },
  ]);

  const move = (id: number, col: string) =>
    setCards((cs) => cs.map((c) => (c.id === id ? { ...c, col } : c)));

  return (
    <div className="flex gap-4">
      {["todo", "done"].map((col) => (
        <div key={col} className="w-40 rounded bg-slate-100 p-2">
          <p className="font-semibold capitalize">{col}</p>
          {cards
            .filter((c) => c.col === col)
            .map((c) => (
              <div key={c.id} className="mt-1 rounded bg-white p-2 text-sm">
                {c.title}
                <button className="ml-1 text-xs text-slate-500 underline" onClick={() => move(c.id, col === "todo" ? "done" : "todo")}>
                  move
                </button>
              </div>
            ))}
        </div>
      ))}
    </div>
  );
}
