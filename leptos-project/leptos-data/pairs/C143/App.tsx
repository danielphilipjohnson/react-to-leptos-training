import { useReducer } from "react";

type Action = { type: "increment" } | { type: "decrement" } | { type: "reset" };

function reducer(state: number, action: Action): number {
  switch (action.type) {
    case "increment":
      return state + 1;
    case "decrement":
      return state - 1;
    case "reset":
      return 0;
  }
}

export default function ReducerCounter() {
  const [count, dispatch] = useReducer(reducer, 0);

  return (
    <div className="flex items-center gap-2">
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        onClick={() => dispatch({ type: "decrement" })}
      >
        −
      </button>
      <span className="w-8 text-center font-mono">{count}</span>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => dispatch({ type: "increment" })}
      >
        +
      </button>
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        onClick={() => dispatch({ type: "reset" })}
      >
        Reset
      </button>
    </div>
  );
}
