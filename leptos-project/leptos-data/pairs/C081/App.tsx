import { useState } from "react";

const imgs = ["red", "green", "blue"];

export default function GalleryLightbox() {
  const [selected, setSelected] = useState<number | null>(null);

  return (
    <div>
      <div className="flex gap-2">
        {imgs.map((c, i) => (
          <button key={c} className={`h-16 w-16 rounded bg-${c}-400`} onClick={() => setSelected(i)} />
        ))}
      </div>
      {selected !== null && (
        <div className="fixed inset-0 flex items-center justify-center bg-black/60" onClick={() => setSelected(null)}>
          <div className={`h-48 w-48 rounded bg-${imgs[selected]}-500`} />
        </div>
      )}
    </div>
  );
}
