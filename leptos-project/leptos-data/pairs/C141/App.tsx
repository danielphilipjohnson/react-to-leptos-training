import { useState } from "react";

type Card = { id: number; text: string };
type Board = Card[][];

const initialBoard: Board = [
  [
    { id: 0, text: "Design" },
    { id: 1, text: "Build" },
  ],
  [{ id: 2, text: "Test" }],
  [],
];

const titles = ["Todo", "Doing", "Done"];

export default function KanbanBoard() {
  const [board, setBoard] = useState<Board>(initialBoard);

  const move = (col: number, id: number, dir: -1 | 1) => {
    const target = col + dir;
    if (target < 0 || target > 2) return;
    setBoard((b) => {
      const next = b.map((column) => [...column]);
      const idx = next[col].findIndex((c) => c.id === id);
      if (idx === -1) return next;
      const [card] = next[col].splice(idx, 1);
      next[target].push(card);
      return next;
    });
  };

  return (
    <div className="flex gap-3">
      {board.map((cards, col) => (
        <div key={col} className="flex-1 rounded border border-slate-300 p-2">
          <h3 className="font-semibold text-slate-700">
            {titles[col]} ({cards.length})
          </h3>
          <ul className="mt-2 list-none pl-0">
            {cards.map((card) => (
              <li key={card.id} className="mb-1 rounded bg-slate-100 p-2">
                <p className="text-sm text-slate-700">{card.text}</p>
                <div className="mt-1 flex gap-1">
                  <button
                    className="rounded bg-slate-200 px-2 text-xs"
                    disabled={col === 0}
                    onClick={() => move(col, card.id, -1)}
                  >
                    ←
                  </button>
                  <button
                    className="rounded bg-slate-200 px-2 text-xs"
                    disabled={col === 2}
                    onClick={() => move(col, card.id, 1)}
                  >
                    →
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
}
