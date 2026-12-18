import { useState } from "react";

type Item = { id: number; text: string; likes: number; liked: boolean };

const initialItems: Item[] = [
  { id: 0, text: "Leptos is fast", likes: 12, liked: false },
  { id: 1, text: "Rust is safe", likes: 8, liked: false },
  { id: 2, text: "WASM is the future", likes: 5, liked: false },
];

export default function OptimisticToggle() {
  const [items, setItems] = useState(initialItems);
  const [error, setError] = useState("");

  const toggleLike = (id: number) => {
    const item = items.find((i) => i.id === id);
    if (!item) return;

    const newLiked = !item.liked;
    const delta = newLiked ? 1 : -1;

    setItems((prev) =>
      prev.map((i) =>
        i.id === id ? { ...i, liked: newLiked, likes: i.likes + delta } : i
      )
    );

    setTimeout(() => {
      if (Math.random() < 0.2) {
        setItems((prev) =>
          prev.map((i) =>
            i.id === id ? { ...i, liked: !newLiked, likes: i.likes - delta } : i
          )
        );
        setError(`Failed to update "${item.text}"`);
        setTimeout(() => setError(""), 3000);
      }
    }, 1000);
  };

  return (
    <div>
      {error && (
        <p className="mb-2 rounded bg-red-100 px-3 py-1.5 text-sm text-red-700">
          {error}
        </p>
      )}
      <ul className="list-none pl-0">
        {items.map((item) => (
          <li key={item.id} className="flex items-center gap-2 py-1">
            <span className="text-slate-700">{item.text}</span>
            <button
              className={
                item.liked
                  ? "ml-auto rounded bg-red-500 px-2 py-1 text-sm text-white"
                  : "ml-auto rounded bg-slate-200 px-2 py-1 text-sm"
              }
              onClick={() => toggleLike(item.id)}
            >
              ♥ {item.likes}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
