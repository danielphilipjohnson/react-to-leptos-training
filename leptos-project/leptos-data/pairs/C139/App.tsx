import { useState } from "react";

function RenderList({
  items,
  renderItem,
}: {
  items: string[];
  renderItem: (item: string, idx: number) => React.ReactNode;
}) {
  return (
    <ul className="mt-2 list-disc pl-5">
      {items.map((item, i) => (
        <li key={i}>{renderItem(item, i)}</li>
      ))}
    </ul>
  );
}

export default function RenderPropList() {
  const [bold, setBold] = useState(false);
  const items = ["alpha", "beta", "gamma"];

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setBold((b) => !b)}
      >
        Toggle bold
      </button>
      <RenderList
        items={items}
        renderItem={(item, i) => (
          <span className={bold ? "font-bold text-slate-900" : "text-slate-700"}>
            {i + 1}. {item}
          </span>
        )}
      />
    </div>
  );
}
