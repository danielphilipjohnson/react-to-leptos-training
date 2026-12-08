export default function Card({ title, body }: { title: string; body: string }) {
  return (
    <div className="rounded border border-slate-200 p-4 shadow-sm">
      <h2 className="text-lg font-semibold text-slate-900">{title}</h2>
      <p className="mt-1 text-slate-600">{body}</p>
    </div>
  );
}
