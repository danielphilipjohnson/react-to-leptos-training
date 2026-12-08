export default function ProgressBar({ percent }: { percent: number }) {
  const clamped = Math.min(100, Math.max(0, percent));

  return (
    <div className="h-2 w-full rounded bg-slate-200">
      <div className="h-2 rounded bg-slate-900" style={{ width: `${clamped}%` }} />
    </div>
  );
}
