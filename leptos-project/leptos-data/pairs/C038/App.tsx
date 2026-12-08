export default function BadgeList({ tags }: { tags: string[] }) {
  return (
    <div className="flex flex-wrap gap-2">
      {tags.map((t) => (
        <span key={t} className="rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700">
          {t}
        </span>
      ))}
    </div>
  );
}
