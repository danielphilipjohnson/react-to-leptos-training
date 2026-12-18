import { useState } from "react";

export default function AttrBinding() {
  const [src, setSrc] = useState("/img/cat.png");
  const [alt, setAlt] = useState("A cat");
  const [title, setTitle] = useState("Cat photo");

  return (
    <div>
      <img src={src} alt={alt} title={title} className="h-24 w-24 rounded" />
      <div className="mt-2 flex flex-col gap-1">
        <button
          className="rounded bg-slate-200 px-3 py-1.5 text-sm"
          onClick={() => setSrc("/img/dog.png")}
        >
          Change src
        </button>
        <button
          className="rounded bg-slate-200 px-3 py-1.5 text-sm"
          onClick={() => setAlt("A dog")}
        >
          Change alt
        </button>
        <button
          className="rounded bg-slate-200 px-3 py-1.5 text-sm"
          onClick={() => setTitle("Dog photo")}
        >
          Change title
        </button>
        <button
          className="rounded bg-slate-900 px-3 py-1.5 text-sm text-white"
          onClick={() => {
            setSrc("/img/cat.png");
            setAlt("A cat");
            setTitle("Cat photo");
          }}
        >
          Reset all
        </button>
      </div>
    </div>
  );
}
