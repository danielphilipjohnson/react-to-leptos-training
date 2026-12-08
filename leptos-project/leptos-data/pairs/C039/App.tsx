import { useState } from "react";

export default function VolumeSlider() {
  const [volume, setVolume] = useState(50);

  return (
    <div className="flex items-center gap-3">
      <span className="text-slate-500">🔇</span>
      <input
        type="range"
        min={0}
        max={100}
        className="w-40"
        value={volume}
        onChange={(e) => setVolume(Number(e.target.value))}
      />
      <span className="w-8 text-slate-900">{volume}</span>
    </div>
  );
}
